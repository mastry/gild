// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2021 The Gleam contributors

use camino::{Utf8Path, Utf8PathBuf};
use ecow::EcoString;
use std::fmt::Write as _;

use gleam_core::{
    Error, Result,
    error::{FileIoAction, FileIoCause, FileKind},
    paths::ProjectPaths,
};
use hexpm::version::{Identifier, Version};

use crate::{
    cli,
    dependencies::{self, parse_gleam_add_specifier},
    fs,
};

pub fn command(paths: &ProjectPaths, packages_to_add: Vec<String>, dev: bool) -> Result<()> {
    let config = crate::config::root_config(paths)?;
    if packages_to_add.iter().any(|name| name == &config.name) {
        return Err(Error::CannotAddSelfAsDependency { name: config.name });
    }

    let mut new_package_requirements = Vec::with_capacity(packages_to_add.len());
    for specifier in packages_to_add {
        new_package_requirements.push(
            parse_gleam_add_specifier(&specifier)
                .map_err(|error| Error::InvalidVersionFormat { reason: error })?,
        );
    }

    // Insert the new packages into the manifest and perform dependency
    // resolution to determine suitable versions
    let manifest = dependencies::resolve_and_download(
        paths,
        cli::Reporter::new(),
        Some((new_package_requirements.clone(), dev)),
        Vec::new(),
        dependencies::DependencyManagerConfig {
            use_manifest: dependencies::UseManifest::Yes,
            check_major_versions: dependencies::CheckMajorVersions::No,
        },
    )?;

    // Pull the selected versions out of the new manifest so we know what they are
    let added: Vec<(EcoString, Version)> = new_package_requirements
        .into_iter()
        .map(|(name, _)| {
            let version = manifest
                .packages
                .iter()
                .find(|package| package.name == name)
                .expect("Added package not found in resolved manifest")
                .version
                .clone();
            tracing::info!(version=%version, "new_package_version_resolved");
            (name, version)
        })
        .collect();

    write_added_packages(paths, &added, dev)
}

/// Records resolved packages as requirements in the project file (`gild.toml`
/// or `gleam.toml`) and in `manifest.toml`.
fn write_added_packages(
    paths: &ProjectPaths,
    added: &[(EcoString, Version)],
    dev: bool,
) -> Result<()> {
    let root_config_path = crate::config::root_config_path(paths)?;
    let mut gleam_toml = read_toml_edit(&root_config_path)?;
    let mut manifest_toml = read_toml_edit(&paths.manifest())?;

    for (added_package, version) in added {
        let added_package = added_package.to_string();

        // Produce a version requirement locked to the major version.
        // i.e. if 1.2.3 is selected we want >= 1.2.3 and < 2.0.0
        let range = format!(
            ">= {} and < {}.0.0",
            version_to_string(version),
            version.major + 1
        );

        // False positive. This package doesn't use the indexing API correctly.
        #[expect(clippy::indexing_slicing)]
        {
            if dev {
                let canonical_name = "dev_dependencies";
                let deprecated_name = "dev-dependencies";
                let has_canonical = gleam_toml.as_table().contains_key(canonical_name);
                let has_deprecated = gleam_toml.as_table().contains_key(deprecated_name);
                if !has_canonical && !has_deprecated {
                    gleam_toml["dev_dependencies"] = toml_edit::table();
                }
                let name = if has_deprecated {
                    deprecated_name
                } else {
                    canonical_name
                };
                gleam_toml[name][&added_package] = toml_edit::value(range.clone());
            } else {
                if !gleam_toml.as_table().contains_key("dependencies") {
                    gleam_toml["dependencies"] = toml_edit::table();
                }
                gleam_toml["dependencies"][&added_package] = toml_edit::value(range.clone());
            }
            manifest_toml["requirements"][&added_package]["version"] = range.into();
        }
    }

    // Write the updated config
    fs::write(&root_config_path, &gleam_toml.to_string())?;
    fs::write(&paths.manifest(), &manifest_toml.to_string())?;

    Ok(())
}

fn read_toml_edit(name: &Utf8Path) -> Result<toml_edit::DocumentMut, Error> {
    fs::read(name)?
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| Error::FileIo {
            kind: FileKind::File,
            action: FileIoAction::Parse,
            path: Utf8PathBuf::from(name),
            cause: FileIoCause::Other(error.to_string()),
        })
}

fn version_to_string(version: &Version) -> String {
    let mut text = String::new();
    write!(
        text,
        "{}.{}.{}",
        version.major, version.minor, version.patch
    )
    .expect("write to a string");

    if !version.pre.is_empty() {
        text.push('-');
        for (i, identifier) in version.pre.iter().enumerate() {
            if i != 0 {
                text.push('.');
            }
            match *identifier {
                Identifier::Numeric(ref id) => text.push_str(&id.to_string()),
                Identifier::AlphaNumeric(ref id) => text.push_str(id),
            }
        }
    }
    if let Some(build) = version.build.as_ref() {
        text.push('+');
        text.push_str(build);
    }
    text
}

#[test]
fn displays_simple_version_correctly() {
    let version = Version {
        major: 1,
        minor: 23,
        patch: 4,
        pre: vec![],
        build: None,
    };

    let displayed = version_to_string(&version);

    assert_eq!(displayed, "1.23.4");
}

#[test]
fn displays_full_version_correctly() {
    let version = Version {
        major: 1,
        minor: 23,
        patch: 4,
        pre: vec![
            Identifier::Numeric(123),
            Identifier::AlphaNumeric("123abc".to_string()),
        ],
        build: Some("12345abc".to_string()),
    };

    let displayed = version_to_string(&version);

    assert_eq!(displayed, "1.23.4-123.123abc+12345abc");
}

#[cfg(test)]
mod config_file_tests {
    use super::*;
    use gleam_core::paths::ProjectPaths;

    const CONFIG: &str = "name = \"app\"\nversion = \"1.0.0\"\n\n[dependencies]\n";

    struct Written {
        _directory: tempfile::TempDir,
        root: Utf8PathBuf,
        config: toml_edit::DocumentMut,
        config_text: String,
        manifest: toml_edit::DocumentMut,
    }

    /// Writes `packages` into a project whose project file is
    /// `config_file_name` with the content `config`. This skips dependency
    /// resolution, so it needs no network access.
    fn write(
        config_file_name: &str,
        config: &str,
        packages: &[(&str, &str)],
        dev: bool,
    ) -> Written {
        let directory = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(root.join(config_file_name), config).unwrap();
        std::fs::write(
            root.join("manifest.toml"),
            "packages = []\n\n[requirements]\n",
        )
        .unwrap();

        let added: Vec<_> = packages
            .iter()
            .map(|(name, version)| (EcoString::from(*name), Version::parse(version).unwrap()))
            .collect();
        write_added_packages(&ProjectPaths::new(root.clone()), &added, dev)
            .expect("write added packages");

        let config_text = std::fs::read_to_string(root.join(config_file_name)).unwrap();
        let manifest_text = std::fs::read_to_string(root.join("manifest.toml")).unwrap();
        Written {
            _directory: directory,
            root,
            config: config_text.parse().unwrap(),
            config_text,
            manifest: manifest_text.parse().unwrap(),
        }
    }

    fn requirement<'a>(
        document: &'a toml_edit::DocumentMut,
        table: &str,
        name: &str,
    ) -> Option<&'a str> {
        document.get(table)?.get(name)?.as_str()
    }

    #[test]
    fn add_edits_gild_toml_when_that_is_the_project_file() {
        let written = write("gild.toml", CONFIG, &[("gleam_javascript", "1.2.3")], false);
        assert_eq!(
            requirement(&written.config, "dependencies", "gleam_javascript"),
            Some(">= 1.2.3 and < 2.0.0")
        );
        assert!(!written.root.join("gleam.toml").exists());
    }

    #[test]
    fn add_edits_gleam_toml_when_that_is_the_project_file() {
        let written = write(
            "gleam.toml",
            CONFIG,
            &[("gleam_javascript", "1.2.3")],
            false,
        );
        assert_eq!(
            requirement(&written.config, "dependencies", "gleam_javascript"),
            Some(">= 1.2.3 and < 2.0.0")
        );
        assert!(!written.root.join("gild.toml").exists());
    }

    #[test]
    fn add_creates_the_dependencies_table_if_missing() {
        let config = "name = \"app\"\nversion = \"1.0.0\"\n";
        let written = write("gild.toml", config, &[("lustre", "5.0.1")], false);
        assert_eq!(
            requirement(&written.config, "dependencies", "lustre"),
            Some(">= 5.0.1 and < 6.0.0")
        );
    }

    #[test]
    fn add_writes_the_requirement_to_the_manifest() {
        let written = write("gild.toml", CONFIG, &[("lustre", "5.0.1")], false);
        let version = written.manifest["requirements"]["lustre"]["version"].as_str();
        assert_eq!(version, Some(">= 5.0.1 and < 6.0.0"));
    }

    #[test]
    fn add_writes_every_package() {
        let written = write(
            "gild.toml",
            CONFIG,
            &[("lustre", "5.0.1"), ("gleam_json", "3.1.0")],
            false,
        );
        assert_eq!(
            requirement(&written.config, "dependencies", "lustre"),
            Some(">= 5.0.1 and < 6.0.0")
        );
        assert_eq!(
            requirement(&written.config, "dependencies", "gleam_json"),
            Some(">= 3.1.0 and < 4.0.0")
        );
        assert!(written.manifest["requirements"]["gleam_json"]["version"].is_str());
    }

    #[test]
    fn add_keeps_prerelease_and_build_in_the_lower_bound() {
        let written = write("gild.toml", CONFIG, &[("lustre", "5.0.0-rc.1+abc")], false);
        assert_eq!(
            requirement(&written.config, "dependencies", "lustre"),
            Some(">= 5.0.0-rc.1+abc and < 6.0.0")
        );
    }

    #[test]
    fn add_dev_writes_dev_dependencies() {
        let written = write("gild.toml", CONFIG, &[("gleeunit", "1.6.0")], true);
        assert_eq!(
            requirement(&written.config, "dev_dependencies", "gleeunit"),
            Some(">= 1.6.0 and < 2.0.0")
        );
        assert_eq!(
            requirement(&written.config, "dependencies", "gleeunit"),
            None
        );
        assert!(written.manifest["requirements"]["gleeunit"]["version"].is_str());
    }

    #[test]
    fn add_dev_uses_the_legacy_dev_dependencies_key_if_present() {
        let config = format!("{CONFIG}\n[dev-dependencies]\nbirdie = \">= 1.0.0 and < 2.0.0\"\n");
        let written = write("gild.toml", &config, &[("gleeunit", "1.6.0")], true);
        assert_eq!(
            requirement(&written.config, "dev-dependencies", "gleeunit"),
            Some(">= 1.6.0 and < 2.0.0")
        );
        assert!(
            written.config.get("dev_dependencies").is_none(),
            "{}",
            written.config_text
        );
    }

    #[test]
    fn add_preserves_existing_content() {
        let config = "\
# The app.
name = \"app\"
version = \"1.0.0\" # bumped by hand

[dependencies]
# Keep this pinned.
gleam_stdlib = \">= 0.60.0 and < 2.0.0\"

[dev_dependencies]
gleeunit = \">= 1.0.0 and < 2.0.0\"
";
        let written = write("gild.toml", config, &[("lustre", "5.0.1")], false);
        assert_eq!(
            written.config_text,
            "\
# The app.
name = \"app\"
version = \"1.0.0\" # bumped by hand

[dependencies]
# Keep this pinned.
gleam_stdlib = \">= 0.60.0 and < 2.0.0\"
lustre = \">= 5.0.1 and < 6.0.0\"

[dev_dependencies]
gleeunit = \">= 1.0.0 and < 2.0.0\"
"
        );
    }
}
