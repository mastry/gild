// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2021 The Gleam contributors

use crate::{
    Error, Result,
    build::{Mode, Target},
    io::FileSystemReader,
    manifest::Base16Checksum,
};

use camino::{Utf8Path, Utf8PathBuf};

pub const ARTEFACT_DIRECTORY_NAME: &str = "_gleam_artefacts";

/// Gild's per-project build folder. Not `build`, so Gleam tooling in the same
/// folder never shares build state.
pub const BUILD_DIRECTORY_NAME: &str = "_gild";

/// The file extensions of source modules. The first is the one used for files
/// created by tooling; the rest are still read everywhere.
pub const SOURCE_EXTENSIONS: [&str; 2] = ["gild", "gleam"];

pub fn is_source_extension(extension: &str) -> bool {
    SOURCE_EXTENSIONS.contains(&extension)
}

/// A regex alternation matching any source extension, for example
/// `gild|gleam`.
pub fn source_extensions_pattern() -> String {
    SOURCE_EXTENSIONS.join("|")
}

/// The name of the project file used by tooling.
pub const PACKAGE_CONFIG_FILE_NAME: &str = "gild.toml";

/// The project file name of Gleam, still read everywhere.
pub const GLEAM_PACKAGE_CONFIG_FILE_NAME: &str = "gleam.toml";

/// Finds the project file of the package in `directory`: `gild.toml` or
/// `gleam.toml`. If the directory has neither, the `gild.toml` path is
/// returned so that callers report their usual "missing config" error. If it
/// has both that is an error.
pub fn package_config_path(
    io: &impl FileSystemReader,
    directory: &Utf8Path,
) -> Result<Utf8PathBuf, Error> {
    let gild = directory.join(PACKAGE_CONFIG_FILE_NAME);
    let gleam = directory.join(GLEAM_PACKAGE_CONFIG_FILE_NAME);
    match (io.is_file(&gild), io.is_file(&gleam)) {
        (true, true) => Err(Error::AmbiguousPackageConfig {
            directory: directory.to_path_buf(),
        }),
        (false, true) => Ok(gleam),
        (_, false) => Ok(gild),
    }
}

#[derive(Debug, Clone)]
pub struct ProjectPaths {
    root: Utf8PathBuf,
}

impl ProjectPaths {
    pub fn new(root: Utf8PathBuf) -> Self {
        Self { root }
    }

    pub fn at_filesystem_root() -> Self {
        let path = if cfg!(target_family = "windows") {
            r"C:\"
        } else {
            "/"
        };

        Self::new(Utf8PathBuf::from(path))
    }

    pub fn root(&self) -> &Utf8Path {
        &self.root
    }

    pub fn root_config(&self, io: &impl FileSystemReader) -> Result<Utf8PathBuf, Error> {
        package_config_path(io, &self.root)
    }

    pub fn readme(&self) -> Utf8PathBuf {
        self.root.join("README.md")
    }

    pub fn manifest(&self) -> Utf8PathBuf {
        self.root.join("manifest.toml")
    }

    pub fn src_directory(&self) -> Utf8PathBuf {
        self.root.join("src")
    }

    pub fn test_directory(&self) -> Utf8PathBuf {
        self.root.join("test")
    }

    pub fn dev_directory(&self) -> Utf8PathBuf {
        self.root.join("dev")
    }

    pub fn build_directory(&self) -> Utf8PathBuf {
        self.root.join(BUILD_DIRECTORY_NAME)
    }

    /// Where the launcher that calls the package's `main` function is written.
    /// Users give this path to bundlers, so it must not change.
    pub fn build_executables_directory(&self) -> Utf8PathBuf {
        self.build_directory().join("bin")
    }

    pub fn build_packages_directory(&self) -> Utf8PathBuf {
        self.build_directory().join("packages")
    }

    pub fn build_git_directory(&self) -> Utf8PathBuf {
        self.build_directory().join("git")
    }

    pub fn build_git_repo(&self, name: &str) -> Utf8PathBuf {
        self.build_git_directory().join(name)
    }

    pub fn build_packages_toml(&self) -> Utf8PathBuf {
        self.build_packages_directory().join("packages.toml")
    }

    pub fn build_packages_package(&self, package_name: &str) -> Utf8PathBuf {
        self.build_packages_directory().join(package_name)
    }

    // build_deps_package_config
    pub fn build_packages_package_config(
        &self,
        package_name: &str,
        io: &impl FileSystemReader,
    ) -> Result<Utf8PathBuf, Error> {
        package_config_path(io, &self.build_packages_package(package_name))
    }

    pub fn build_export_hex_tarball(&self, package_name: &str, version: &str) -> Utf8PathBuf {
        self.build_directory()
            .join(format!("{package_name}-{version}.tar"))
    }

    pub fn build_directory_for_mode(&self, mode: Mode) -> Utf8PathBuf {
        self.build_directory().join(mode.to_string())
    }

    pub fn build_documentation_directory(&self, package: &str) -> Utf8PathBuf {
        self.build_directory_for_mode(Mode::Dev)
            .join("docs")
            .join(package)
    }

    pub fn build_directory_for_target(&self, mode: Mode, target: Target) -> Utf8PathBuf {
        let target = match target {
            Target::JavaScript => "javascript",
        };
        self.build_directory_for_mode(mode).join(target)
    }

    /// Note this uses the "application name", not the name of this package.
    /// This is because in BEAM applications one can specify an application
    /// name that is not the same as the Hex package name. Ideally we would
    /// always use the package name, but the BEAM runtime knows nothing
    /// about packages, only applications, so it will look on the filesystem
    /// for the application name when loading it.
    pub fn build_directory_for_package(
        &self,
        mode: Mode,
        target: Target,
        application_name: &str,
    ) -> Utf8PathBuf {
        self.build_directory_for_target(mode, target)
            .join(application_name)
    }

    pub fn build_packages_ebins_glob(&self, mode: Mode, target: Target) -> Utf8PathBuf {
        self.build_directory_for_package(mode, target, "*")
            .join("ebin")
    }

    /// A path to a special file that contains the version of gleam
    /// that last built the artefacts along with build-impacting
    /// configuration, such as whether to generate source maps. If
    /// this file does not match the current version of gleam we
    /// will rebuild from scratch
    pub fn build_configuration_fingerprint(&self, mode: Mode, target: Target) -> Utf8PathBuf {
        self.build_directory_for_target(mode, target)
            .join("fingerprint")
    }

    /// The path to the source project file for a path dependency.
    pub fn path_dependency_config_path(
        &self,
        dependency_path: &Utf8Path,
        io: &impl FileSystemReader,
    ) -> Result<Utf8PathBuf, Error> {
        package_config_path(io, &self.root().join(dependency_path))
    }

    pub fn dependency_gleam_toml_fingerprint_path(&self, dependency_name: &str) -> Utf8PathBuf {
        self.build_packages_directory()
            .join(format!("{}.config_fingerprint", dependency_name))
    }
}

pub fn global_package_cache_package_tarball(checksum: &Base16Checksum) -> Utf8PathBuf {
    global_packages_cache().join(format!("{}.tar", checksum.base_16_encoded_string()))
}

pub fn global_hexpm_oauth_credentials_path() -> Utf8PathBuf {
    global_hexpm_cache().join("credentials.toml")
}

pub fn global_hexpm_legacy_credentials_path() -> Utf8PathBuf {
    global_hexpm_cache().join("credentials")
}

fn global_hexpm_cache() -> Utf8PathBuf {
    default_global_cache().join("hex").join("hexpm")
}

fn global_packages_cache() -> Utf8PathBuf {
    global_hexpm_cache().join("packages")
}

pub fn default_global_cache() -> Utf8PathBuf {
    Utf8PathBuf::from_path_buf(
        dirs_next::cache_dir()
            .expect("Failed to determine user cache directory")
            .join("gild"),
    )
    .expect("Non Utf8 Path")
}

pub fn unnest(within: &Utf8Path) -> Utf8PathBuf {
    let mut path = Utf8PathBuf::new();
    for _ in within {
        path = path.join("..");
    }
    path
}

#[test]
fn paths() {
    assert!(default_global_cache().ends_with("gild"));

    assert!(global_packages_cache().ends_with("hex/hexpm/packages"));

    assert!(
        global_package_cache_package_tarball(&Base16Checksum(vec![0, 0, 0, 0]))
            .ends_with("hex/hexpm/packages/00000000.tar")
    );

    assert!(
        global_package_cache_package_tarball(&Base16Checksum(vec![0x3A, 0x21, 0xF4]))
            .ends_with("hex/hexpm/packages/3A21F4.tar")
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::{FileSystemWriter, memory::InMemoryFileSystem};

    fn io_with(files: &[&str]) -> InMemoryFileSystem {
        let io = InMemoryFileSystem::new();
        for file in files {
            io.write(Utf8Path::new(file), "").unwrap();
        }
        io
    }

    #[test]
    fn build_directory_is_gild() {
        let paths = ProjectPaths::new(Utf8PathBuf::from("/app"));
        assert_eq!(paths.build_directory(), Utf8PathBuf::from("/app/_gild"));
        assert_eq!(
            paths.build_packages_directory(),
            Utf8PathBuf::from("/app/_gild/packages")
        );
        assert_eq!(
            paths.build_directory_for_package(Mode::Dev, Target::JavaScript, "app"),
            Utf8PathBuf::from("/app/_gild/dev/javascript/app")
        );
    }

    #[test]
    fn package_config_path_only_gild() {
        let io = io_with(&["/app/gild.toml"]);
        assert_eq!(
            package_config_path(&io, Utf8Path::new("/app")),
            Ok(Utf8PathBuf::from("/app/gild.toml"))
        );
    }

    #[test]
    fn package_config_path_only_gleam() {
        let io = io_with(&["/app/gleam.toml"]);
        assert_eq!(
            package_config_path(&io, Utf8Path::new("/app")),
            Ok(Utf8PathBuf::from("/app/gleam.toml"))
        );
    }

    #[test]
    fn package_config_path_both() {
        let io = io_with(&["/app/gild.toml", "/app/gleam.toml"]);
        assert_eq!(
            package_config_path(&io, Utf8Path::new("/app")),
            Err(Error::AmbiguousPackageConfig {
                directory: Utf8PathBuf::from("/app")
            })
        );
    }

    #[test]
    fn package_config_path_neither() {
        let io = io_with(&["/app/src/app.gild"]);
        assert_eq!(
            package_config_path(&io, Utf8Path::new("/app")),
            Ok(Utf8PathBuf::from("/app/gild.toml"))
        );
    }
}
