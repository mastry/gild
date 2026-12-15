// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2023 The Gleam contributors

use ecow::EcoString;
use gleam_core::{
    Error, Result,
    config::is_valid_package_name,
    error::{FileIoAction, FileIoCause, FileKind},
    paths::ProjectPaths,
};

use crate::{cli, fs};

pub fn command(paths: &ProjectPaths, packages: Vec<String>) -> Result<()> {
    // Read gild.toml (or gleam.toml) so we can remove deps from it
    let root_config = crate::config::root_config_path(paths)?;
    let mut toml = fs::read(&root_config)?
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| Error::FileIo {
            kind: FileKind::File,
            action: FileIoAction::Parse,
            path: root_config.to_path_buf(),
            cause: FileIoCause::Other(error.to_string()),
        })?;

    let invalid_package_names: Vec<String> = packages
        .iter()
        .filter(|package| !is_valid_package_name(package))
        .cloned()
        .collect();

    if !invalid_package_names.is_empty() {
        // dev-dependencies is the old deprecated name for dev_dependencies
        let dependencies = ["dependencies", "dev_dependencies", "dev-dependencies"]
            .into_iter()
            .filter_map(|section| toml.get(section)?.as_table_like())
            .flat_map(|deps| deps.iter().map(|(name, _)| EcoString::from(name)))
            .collect();

        return Err(Error::RemovedPackageNamesInvalid {
            packages: invalid_package_names,
            dependencies,
        });
    }

    // Remove the specified dependencies
    let mut packages_not_exist = vec![];
    for package_to_remove in packages.iter() {
        let remove = |toml: &mut toml_edit::DocumentMut, name| {
            toml[name]
                .as_table_like_mut()
                .and_then(|deps| deps.remove(package_to_remove))
        };

        // dev-dependencies is the old deprecated name for dev_dependencies
        let removed = remove(&mut toml, "dependencies")
            .or_else(|| remove(&mut toml, "dev_dependencies"))
            .or_else(|| remove(&mut toml, "dev-dependencies"));

        if removed.is_none() {
            packages_not_exist.push(package_to_remove.into());
        }
    }

    if !packages_not_exist.is_empty() {
        return Err(Error::RemovedPackagesNotExist {
            packages: packages_not_exist,
        });
    }

    // Write the updated config
    fs::write(root_config.as_path(), &toml.to_string())?;

    // If there's no manifest yet (e.g. the project has never been built) we
    // don't need to clean it up. `cleanup` reads manifest.toml unconditionally
    // and that failed with a confusing "File IO failure" before this guard.
    if paths.manifest().exists() {
        _ = crate::dependencies::cleanup(paths, cli::Reporter::new())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use camino::Utf8PathBuf;

    const CONFIG: &str =
        "name = \"app\"\nversion = \"1.0.0\"\n\n[dependencies]\nwibble = \">= 1.0.0\"\n";

    fn remove_from_project_with(config_file_name: &str) -> (tempfile::TempDir, Utf8PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
        std::fs::write(root.join(config_file_name), CONFIG).unwrap();
        command(&ProjectPaths::new(root.clone()), vec!["wibble".into()]).unwrap();
        (directory, root)
    }

    #[test]
    fn remove_edits_gild_toml_when_that_is_the_project_file() {
        let (_directory, root) = remove_from_project_with("gild.toml");
        let gild = std::fs::read_to_string(root.join("gild.toml")).unwrap();
        assert!(!gild.contains("wibble"), "{gild}");
        assert!(!root.join("gleam.toml").exists());
    }

    #[test]
    fn remove_edits_gleam_toml_when_that_is_the_project_file() {
        let (_directory, root) = remove_from_project_with("gleam.toml");
        let gleam = std::fs::read_to_string(root.join("gleam.toml")).unwrap();
        assert!(!gleam.contains("wibble"), "{gleam}");
        assert!(!root.join("gild.toml").exists());
    }

    #[test]
    fn remove_with_both_project_files_is_ambiguous() {
        let directory = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
        std::fs::write(root.join("gild.toml"), CONFIG).unwrap();
        std::fs::write(root.join("gleam.toml"), CONFIG).unwrap();
        let error = command(&ProjectPaths::new(root.clone()), vec!["wibble".into()]).unwrap_err();
        assert_eq!(error, Error::AmbiguousPackageConfig { directory: root });
    }
}
