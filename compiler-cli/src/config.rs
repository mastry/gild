// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2021 The Gleam contributors

use camino::{Utf8Path, Utf8PathBuf};

use crate::fs::ProjectIO;

use gleam_core::{
    config::PackageConfig,
    error::{Error, FileIoAction, FileIoCause, FileKind},
    manifest::{Manifest, ManifestPackage, ManifestPackageSource},
    paths::{ProjectPaths, SOURCE_EXTENSIONS, package_config_path},
};

#[derive(Debug, Clone, Copy)]
pub enum PackageKind {
    Dependency,
    Root,
}

/// Get the config for a dependency module. Return the config for the current
/// project if a dependency doesn't have a config file.
pub fn find_package_config_for_module(
    mod_path: &str,
    manifest: &Manifest,
    project_paths: &ProjectPaths,
) -> Result<(PackageConfig, PackageKind), Error> {
    for package in &manifest.packages {
        // Not a Gleam package
        if !package.build_tools.contains(&"gleam".into()) {
            continue;
        }

        let root = package_root(package, project_paths);
        let module_path = root.join("src").join(mod_path);

        // This package doesn't have the module we're looking for
        if !SOURCE_EXTENSIONS
            .iter()
            .any(|extension| module_path.with_extension(extension).is_file())
        {
            continue;
        }

        let configuration = read_in_directory(&root)?;
        return Ok((configuration, PackageKind::Dependency));
    }

    Ok((root_config(project_paths)?, PackageKind::Root))
}

fn package_root(package: &ManifestPackage, project_paths: &ProjectPaths) -> Utf8PathBuf {
    match &package.source {
        ManifestPackageSource::Local { path } => project_paths.root().join(path),

        ManifestPackageSource::Hex { .. }
        | ManifestPackageSource::Git { .. }
        | ManifestPackageSource::Bundled => project_paths.build_packages_package(&package.name),
    }
}

pub fn root_config(paths: &ProjectPaths) -> Result<PackageConfig, Error> {
    read(root_config_path(paths)?)
}

/// The path of the root project's `gild.toml` or `gleam.toml`.
pub fn root_config_path(paths: &ProjectPaths) -> Result<Utf8PathBuf, Error> {
    paths.root_config(&ProjectIO::new())
}

/// Read the `gild.toml` or `gleam.toml` of the package in a directory.
pub fn read_in_directory(directory: &Utf8Path) -> Result<PackageConfig, Error> {
    read(package_config_path(&ProjectIO::new(), directory)?)
}

pub fn read(config_path: Utf8PathBuf) -> Result<PackageConfig, Error> {
    let toml = crate::fs::read(&config_path)?;
    let config: PackageConfig = toml::from_str(&toml).map_err(|error| Error::FileIo {
        action: FileIoAction::Parse,
        kind: FileKind::File,
        path: config_path,
        cause: FileIoCause::Other(error.to_string()),
    })?;
    config.check_gleam_compatibility()?;
    Ok(config)
}

pub fn ensure_config_exists(paths: &ProjectPaths) -> Result<(), Error> {
    let path = root_config_path(paths)?;
    if !path.is_file() {
        return Err(Error::FileIo {
            action: FileIoAction::Read,
            kind: FileKind::File,
            path,
            cause: FileIoCause::NotFound,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gleam_core::manifest::Base16Checksum;

    #[test]
    fn package_root_hex() {
        let paths = ProjectPaths::new(Utf8PathBuf::from("/app"));
        let package = ManifestPackage {
            name: "the_package".into(),
            version: hexpm::version::Version::new(1, 0, 0),
            build_tools: vec!["gleam".into()],
            otp_app: None,
            requirements: vec![],
            source: ManifestPackageSource::Hex {
                outer_checksum: Base16Checksum(vec![]),
            },
        };
        assert_eq!(
            package_root(&package, &paths),
            Utf8PathBuf::from("/app/build/packages/the_package")
        );
    }

    #[test]
    fn package_root_git() {
        let paths = ProjectPaths::new(Utf8PathBuf::from("/app"));
        let package = ManifestPackage {
            name: "the_package".into(),
            version: hexpm::version::Version::new(1, 0, 0),
            build_tools: vec!["gleam".into()],
            otp_app: None,
            requirements: vec![],
            source: ManifestPackageSource::Git {
                repo: "repo".into(),
                commit: "commit".into(),
                path: None,
            },
        };
        assert_eq!(
            package_root(&package, &paths),
            Utf8PathBuf::from("/app/build/packages/the_package")
        );
    }

    #[test]
    fn package_root_local() {
        let paths = ProjectPaths::new(Utf8PathBuf::from("/app"));
        let package = ManifestPackage {
            name: "the_package".into(),
            version: hexpm::version::Version::new(1, 0, 0),
            build_tools: vec!["gleam".into()],
            otp_app: None,
            requirements: vec![],
            source: ManifestPackageSource::Local {
                path: Utf8PathBuf::from("../wibble"),
            },
        };
        assert_eq!(
            package_root(&package, &paths),
            Utf8PathBuf::from("/app/../wibble")
        );
    }
}

#[cfg(test)]
mod config_file_tests {
    use super::*;

    fn project_with(files: &[&str]) -> (tempfile::TempDir, ProjectPaths) {
        let directory = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
        for file in files {
            std::fs::write(root.join(file), "name = \"app\"\nversion = \"1.0.0\"\n").unwrap();
        }
        (directory, ProjectPaths::new(root))
    }

    #[test]
    fn root_config_reads_gild_toml() {
        let (_directory, paths) = project_with(&["gild.toml"]);
        assert_eq!(root_config(&paths).unwrap().name, "app");
    }

    #[test]
    fn root_config_reads_gleam_toml() {
        let (_directory, paths) = project_with(&["gleam.toml"]);
        assert_eq!(root_config(&paths).unwrap().name, "app");
    }

    #[test]
    fn root_config_with_both_files_is_ambiguous() {
        let (_directory, paths) = project_with(&["gild.toml", "gleam.toml"]);
        assert_eq!(
            root_config(&paths).unwrap_err(),
            Error::AmbiguousPackageConfig {
                directory: paths.root().to_path_buf()
            }
        );
    }

    #[test]
    fn ensure_config_exists_accepts_either_file() {
        for file in ["gild.toml", "gleam.toml"] {
            let (_directory, paths) = project_with(&[file]);
            assert_eq!(ensure_config_exists(&paths), Ok(()));
        }
        let (_directory, paths) = project_with(&[]);
        assert!(ensure_config_exists(&paths).is_err());
    }

    #[test]
    fn project_root_is_found_by_either_file() {
        for file in ["gild.toml", "gleam.toml"] {
            let (_directory, paths) = project_with(&[file]);
            let nested = paths.root().join("src");
            std::fs::create_dir(&nested).unwrap();
            assert_eq!(
                crate::fs::get_project_root(nested).unwrap(),
                paths.root().to_path_buf()
            );
        }
    }
}
