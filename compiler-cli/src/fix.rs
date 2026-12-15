// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2023 The Gleam contributors

use std::rc::Rc;

use gleam_core::{
    Error, Result, Warning,
    analyse::TargetSupport,
    build::{Codegen, Compile, Mode, Options},
    error::{FileIoAction, FileIoCause, FileKind},
    paths::ProjectPaths,
    type_,
    warning::VectorWarningEmitterIO,
};
use hexpm::version::Version;

use crate::{build, cli};

pub fn run(paths: &ProjectPaths) -> Result<()> {
    // When running gleam fix we want all the compilation warnings to be hidden,
    // at the same time we need to access those to apply the fixes: so we
    // accumulate those into a vector.
    let warnings = Rc::new(VectorWarningEmitterIO::new());
    let _built = build::main_with_warnings(
        paths,
        Options {
            root_target_support: TargetSupport::Enforced,
            warnings_as_errors: false,
            codegen: Codegen::DepsOnly,
            compile: Compile::All,
            mode: Mode::Dev,
            target: None,
            no_print_progress: false,
        },
        build::download_dependencies(paths, cli::Reporter::new())?,
        warnings.clone(),
    )?;
    let warnings = warnings.take();

    fix_minimum_required_version(paths, warnings)?;

    println!("Done!");
    Ok(())
}

fn fix_minimum_required_version(paths: &ProjectPaths, warnings: Vec<Warning>) -> Result<()> {
    let Some(minimum_required_version) = minimum_required_version_from_warnings(warnings) else {
        return Ok(());
    };

    // Set the version requirement in gild.toml (or gleam.toml)
    let root_config = crate::config::root_config_path(paths)?;
    let mut toml = crate::fs::read(&root_config)?
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| Error::FileIo {
            kind: FileKind::File,
            action: FileIoAction::Parse,
            path: root_config.to_path_buf(),
            cause: FileIoCause::Other(error.to_string()),
        })?;

    #[expect(clippy::indexing_slicing)]
    {
        toml["gleam"] = toml_edit::value(format!(">= {minimum_required_version}"));
    }

    // Write the updated config
    crate::fs::write(root_config.as_path(), &toml.to_string())?;

    println!("- Set required Gleam version to \">= {minimum_required_version}\"");
    Ok(())
}

/// Returns the highest minimum required version among all warnings requiring a
/// specific Gleam version that is not allowed by the `gleam` version contraint
/// in the `gleam.toml`.
fn minimum_required_version_from_warnings(warnings: Vec<Warning>) -> Option<Version> {
    warnings
        .iter()
        .filter_map(|warning| match warning {
            Warning::Type { warning, .. } => match warning.as_ref() {
                type_::Warning::FeatureRequiresHigherGleamVersion {
                    minimum_required_version,
                    ..
                } => Some(minimum_required_version),
                _ => None,
            },
            _ => None,
        })
        .reduce(std::cmp::max)
        .cloned()
}

#[cfg(test)]
mod config_file_tests {
    use super::*;
    use camino::Utf8PathBuf;

    const CONFIG: &str = "name = \"app\"\nversion = \"1.0.0\"\n";

    fn fix_project_with(config_file_name: &str) -> (tempfile::TempDir, Utf8PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
        std::fs::write(root.join(config_file_name), CONFIG).unwrap();
        let warnings = vec![Warning::Type {
            path: "src/app.gleam".into(),
            src: "".into(),
            warning: Box::new(type_::Warning::FeatureRequiresHigherGleamVersion {
                location: Default::default(),
                minimum_required_version: Version::new(1, 2, 0),
                wrongfully_allowed_version: Version::new(1, 0, 0),
                feature_kind: type_::error::FeatureKind::LabelShorthandSyntax,
            }),
        }];
        fix_minimum_required_version(&ProjectPaths::new(root.clone()), warnings).unwrap();
        (directory, root)
    }

    #[test]
    fn fix_edits_gild_toml_when_that_is_the_project_file() {
        let (_directory, root) = fix_project_with("gild.toml");
        let gild = std::fs::read_to_string(root.join("gild.toml")).unwrap();
        assert!(gild.contains("gleam = \">= 1.2.0\""), "{gild}");
        assert!(!root.join("gleam.toml").exists());
    }

    #[test]
    fn fix_edits_gleam_toml_when_that_is_the_project_file() {
        let (_directory, root) = fix_project_with("gleam.toml");
        let gleam = std::fs::read_to_string(root.join("gleam.toml")).unwrap();
        assert!(gleam.contains("gleam = \">= 1.2.0\""), "{gleam}");
        assert!(!root.join("gild.toml").exists());
    }
}
