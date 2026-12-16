// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Packages bundled with the compiler (D11 in the design doc).
//!
//! The packages in the repository's `stdlib/` directory are embedded in the
//! binary by `build.rs`. When any package requires one of them, the bundled
//! copy is used in place of the Hex one, whatever version range was asked
//! for. A path requirement on a bundled package is still honoured, so a
//! bundled package can be developed against a local copy of another.
//!
//! Bundled packages are written to `build/packages/<name>`, like Hex packages.
//! A stamp file holding a hash of the embedded files records which copy is on
//! disc, so the files are only rewritten when the compiler's copy changes.

use camino::Utf8Path;
use ecow::EcoString;
use gleam_core::{
    Error, Result,
    config::PackageConfig,
    error::{FileIoAction, FileKind},
    manifest::{Manifest, ManifestPackageSource},
    paths::ProjectPaths,
};

use crate::fs;

pub struct BundledPackage {
    pub name: &'static str,
    /// A hash of the package's embedded files.
    pub hash: &'static str,
    /// Paths relative to the package root, with their contents.
    pub files: &'static [(&'static str, &'static [u8])],
}

include!(concat!(env!("OUT_DIR"), "/bundled_packages.rs"));

const STAMP_FILE: &str = ".bundled";

pub fn get(name: &str) -> Option<&'static BundledPackage> {
    PACKAGES.iter().find(|package| package.name == name)
}

pub fn is_bundled(name: &str) -> bool {
    get(name).is_some()
}

impl BundledPackage {
    pub fn config(&self) -> Result<PackageConfig> {
        let (file, bytes) = self
            .files
            .iter()
            .find(|(path, _)| matches!(*path, "gild.toml" | "gleam.toml"))
            .expect("bundled package has a gild.toml or gleam.toml");
        let toml = std::str::from_utf8(bytes).expect("bundled config file is UTF-8");
        toml::from_str(toml).map_err(|error| Error::FileIo {
            action: FileIoAction::Parse,
            kind: FileKind::File,
            path: format!("<bundled>/{}/{file}", self.name).into(),
            cause: gleam_core::error::FileIoCause::Other(error.to_string()),
        })
    }

    pub fn name(&self) -> EcoString {
        self.name.into()
    }

    /// Write the package to `dir` unless the copy already there is this one.
    fn write_to(&self, dir: &Utf8Path) -> Result<()> {
        let stamp = dir.join(STAMP_FILE);
        if stamp.is_file() && fs::read(&stamp)? == self.hash {
            return Ok(());
        }
        if dir.exists() {
            fs::delete_directory(dir)?;
        }
        for (path, bytes) in self.files {
            let path = dir.join(path);
            if let Some(parent) = path.parent() {
                fs::mkdir(parent)?;
            }
            fs::write_bytes(&path, bytes)?;
        }
        fs::write(&stamp, self.hash)
    }
}

/// Write every bundled package in the manifest to the build directory.
pub fn write_packages(paths: &ProjectPaths, manifest: &Manifest) -> Result<()> {
    for package in &manifest.packages {
        match package.source {
            ManifestPackageSource::Bundled => {
                let bundled = get(&package.name).ok_or_else(|| Error::UnknownBundledPackage {
                    package: package.name.clone(),
                })?;
                bundled.write_to(&paths.build_packages_package(&package.name))?;
            }
            ManifestPackageSource::Hex { .. }
            | ManifestPackageSource::Git { .. }
            | ManifestPackageSource::Local { .. } => (),
        }
    }
    Ok(())
}

#[test]
fn bundled_configs_parse() {
    assert!(!PACKAGES.is_empty());
    for package in PACKAGES {
        let config = package.config().expect("bundled config file parses");
        assert_eq!(config.name, package.name);
    }
}
