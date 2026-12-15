// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gleam contributors

use camino::Utf8PathBuf;
use gleam_cli::{Command, Docs, ExportTarget};
use gleam_core::build::Target;

fn package(package: &str) -> Utf8PathBuf {
    let path = std::env::current_dir()
        .unwrap()
        .join("packages")
        .join(package);
    Utf8PathBuf::from_path_buf(path).unwrap()
}

#[test]
fn javascript_prelude() {
    let out = tempfile::NamedTempFile::new().unwrap();
    let path = Utf8PathBuf::from(out.path().as_os_str().to_str().unwrap());
    Command::Export(ExportTarget::JavaScriptPrelude {
        output: Some(path.clone()),
    })
    .run(package("hello_joe"))
    .unwrap();
    let contents = std::fs::read_to_string(path).unwrap();
    assert_eq!(contents, gleam_core::javascript::PRELUDE);
}

#[test]
fn typescript_prelude() {
    let out = tempfile::NamedTempFile::new().unwrap();
    let path = Utf8PathBuf::from(out.path().as_os_str().to_str().unwrap());
    Command::Export(ExportTarget::TypeScriptPrelude {
        output: Some(path.clone()),
    })
    .run(package("hello_joe"))
    .unwrap();
    let contents = std::fs::read_to_string(path).unwrap();
    assert_eq!(contents, gleam_core::javascript::PRELUDE_TS_DEF);
}

#[test]
fn package_information() {
    let out = tempfile::NamedTempFile::new().unwrap();
    let path = Utf8PathBuf::from(out.path().as_os_str().to_str().unwrap());
    Command::Export(ExportTarget::PackageInformation {
        output: Some(path.clone()),
    })
    .run(package("hello_joe"))
    .unwrap();
    let contents = std::fs::read_to_string(path).unwrap();
    insta::assert_snapshot!(contents);
}

#[test]
fn package_interface() {
    let out = tempfile::NamedTempFile::new().unwrap();
    let path = Utf8PathBuf::from(out.path().as_os_str().to_str().unwrap());
    Command::Export(ExportTarget::PackageInterface {
        output: Some(path.clone()),
    })
    .run(package("hello_joe"))
    .unwrap();
    let contents = std::fs::read_to_string(path).unwrap();
    insta::assert_snapshot!(contents);
}

#[test]
fn docs_build_with_invalid_symlink() {
    let package_directory = package("docs_invalid_symlink");

    let error = Command::Docs(Docs::Build {
        open: false,
        target: None,
    })
    .run(package_directory)
    .expect_err("This should fail due to invalid symlink")
    .pretty_string();
    assert!(error.contains(
        "This documentation page source path falls outside the package directory, so
it could not be read."
    ));
    assert!(error.contains("All documentation pages files must be inside the package itself."));
}

#[test]
fn unicode_path() {
    let package = package("hello_joe");

    // Move to a location that has non-ascii characters in the path

    let temporary_directory = tempfile::TempDir::new().unwrap();
    let output_directory =
        Utf8PathBuf::from(temporary_directory.path().as_os_str().to_str().unwrap());
    let working_directory = output_directory.join("🤙🫆🫎🎀🎠");

    fs_extra::dir::copy(
        package,
        &working_directory,
        &fs_extra::dir::CopyOptions::new().copy_inside(true),
    )
    .unwrap();

    // Reset any existing state

    let build = working_directory.join("build");
    if build.exists() {
        std::fs::remove_dir_all(&build).unwrap();
    }

    // Build

    Command::Build {
        warnings_as_errors: false,
        target: Some(Target::JavaScript),
        no_print_progress: true,
    }
    .run(working_directory.clone())
    .unwrap();

    assert!(build.exists(), "project should have been compiled");
}

#[test]
fn publish_v0_package() {
    let package = package("v0");

    let error = Command::Publish {
        replace: false,
        yes: true,
    }
    .run(package)
    .unwrap_err();

    insta::assert_snapshot!("Cannot publish v0 package", &error.pretty_string());
}
