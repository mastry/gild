// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2025 The Gleam contributors

use std::time::SystemTime;

use camino::Utf8Path;
use gleam_core::{Error, io::FileSystemWriter, paths::ProjectPaths};

use crate::{files::FileSystemProxy, tests::Action};

use super::LanguageServerTestIO;

type Router = crate::router::Router<LanguageServerTestIO, LanguageServerTestIO>;

#[test]
fn recompile_after_no_changes_does_not_redownload_dependencies() {
    let paths = ProjectPaths::new("/app".into());
    let (io, mut router) = set_up_minimal_router(&paths);

    compile(&mut router, &paths).expect("Pre-condition: Initial compile should succeed");

    {
        let mut actions = io.actions.lock().unwrap();
        assert!(
            actions.contains(&Action::DownloadDependencies),
            "Expectation: Initial compile should download dependencies"
        );
        actions.clear();
    }

    compile(&mut router, &paths).expect("Recompile should succeed");

    {
        let actions = io.actions.lock().unwrap();
        assert!(
            !actions.contains(&Action::DownloadDependencies),
            "Recompile should not re-download dependencies"
        );
    }
}

#[test]
fn deleting_build_dir_redownloads_dependencies() {
    let paths = ProjectPaths::new("/app".into());
    let (io, mut router) = set_up_minimal_router(&paths);

    _ = compile(&mut router, &paths);
    io.actions.lock().unwrap().clear();

    io.delete_directory(&paths.build_directory()).unwrap();
    compile(&mut router, &paths).expect("Compile after deleting build directory should succeed");
    let actions = io.actions.lock().unwrap();
    assert!(
        actions.contains(&Action::DownloadDependencies),
        "Compile after deleting build directory should re-download dependencies"
    );
}

#[test]
fn changing_config_redownloads_dependencies() {
    let paths = ProjectPaths::new("/app".into());
    let (io, mut router) = set_up_minimal_router(&paths);

    _ = compile(&mut router, &paths);
    io.actions.lock().unwrap().clear();

    let toml = r#"name = "wobble"
    version = "1.0.0""#;
    io.write(&paths.root_config(&io).unwrap(), toml).unwrap();
    io.io
        .try_set_modification_time(&paths.root_config(&io).unwrap(), SystemTime::now())
        .unwrap();

    compile(&mut router, &paths).expect("Compile after changing gleam.toml should succeed");

    {
        let actions = io.actions.lock().unwrap();
        assert!(
            actions.contains(&Action::DownloadDependencies),
            "Compile after changing gleam.toml should re-download dependencies"
        );
    }
}

#[test]
fn editing_gild_toml_redownloads_dependencies() {
    let paths = ProjectPaths::new("/app".into());
    let io = LanguageServerTestIO::new();
    let mut router = Router::new(io.clone(), FileSystemProxy::new(io.clone()));
    io.write(
        Utf8Path::new("/app/gild.toml"),
        "name = \"wibble\"\nversion = \"1.0.0\"",
    )
    .unwrap();

    compile(&mut router, &paths).expect("Compile with gild.toml should succeed");
    io.actions.lock().unwrap().clear();

    io.write(
        Utf8Path::new("/app/gild.toml"),
        "name = \"wobble\"\nversion = \"1.0.0\"",
    )
    .unwrap();
    io.io
        .try_set_modification_time(Utf8Path::new("/app/gild.toml"), SystemTime::now())
        .unwrap();

    compile(&mut router, &paths).expect("Compile after changing gild.toml should succeed");
    assert!(
        io.actions
            .lock()
            .unwrap()
            .contains(&Action::DownloadDependencies),
        "Compile after changing gild.toml should re-download dependencies"
    );
}

#[test]
fn gild_file_in_gild_toml_project_resolves_to_that_project() {
    let io = LanguageServerTestIO::new();
    let router = Router::new(io.clone(), FileSystemProxy::new(io.clone()));
    io.write(Utf8Path::new("/app/gild.toml"), "name = \"app\"")
        .unwrap();
    io.write(Utf8Path::new("/app/src/app.gild"), "").unwrap();

    assert_eq!(
        router.project_path(Utf8Path::new("/app/src/app.gild")),
        Some("/app".into())
    );
}

#[test]
fn gild_file_in_gleam_toml_project_resolves_to_that_project() {
    let io = LanguageServerTestIO::new();
    let router = Router::new(io.clone(), FileSystemProxy::new(io.clone()));
    io.write(Utf8Path::new("/app/gleam.toml"), "name = \"app\"")
        .unwrap();
    io.write(Utf8Path::new("/app/src/app.gild"), "").unwrap();

    assert_eq!(
        router.project_path(Utf8Path::new("/app/src/app.gild")),
        Some("/app".into())
    );
}

#[test]
fn directory_with_both_config_files_is_reported_not_panicked_on() {
    let io = LanguageServerTestIO::new();
    let mut router = Router::new(io.clone(), FileSystemProxy::new(io.clone()));
    io.write(Utf8Path::new("/app/gild.toml"), "name = \"app\"")
        .unwrap();
    io.write(Utf8Path::new("/app/gleam.toml"), "name = \"app\"")
        .unwrap();
    io.write(Utf8Path::new("/app/src/app.gild"), "").unwrap();

    let error = router
        .project_for_path("/app/src/app.gild".into())
        .map(|_| ())
        .expect_err("ambiguous project files");
    assert_eq!(
        error,
        Error::AmbiguousPackageConfig {
            directory: "/app".into()
        }
    );
}

fn compile(router: &mut Router, paths: &ProjectPaths) -> Result<(), Error> {
    router
        .project_for_path(paths.root().into())
        .unwrap()
        .unwrap()
        .engine
        .compile_please()
        .result
}

fn set_up_minimal_router(paths: &ProjectPaths) -> (LanguageServerTestIO, Router) {
    let io = LanguageServerTestIO::new();
    let router = Router::new(io.clone(), FileSystemProxy::new(io.clone()));

    let toml = r#"name = "wibble"
    version = "1.0.0""#;

    io.write(&paths.root_config(&io).unwrap(), toml).unwrap();
    (io, router)
}
