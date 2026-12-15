// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

#[cfg(test)]
mod generated_tests;

use camino::Utf8PathBuf;
use gleam_core::{
    analyse::TargetSupport,
    build::{Codegen, Compile, Mode, NullTelemetry, Options, ProjectCompiler, Telemetry},
    config::PackageConfig,
    io::{FileSystemReader, FileSystemWriter},
    paths::ProjectPaths,
    warning::VectorWarningEmitterIO,
};
use std::rc::Rc;

pub fn prepare(path: &str, mode: Mode) -> String {
    let root = Utf8PathBuf::from(path).canonicalize_utf8().unwrap();
    let filesystem = test_helpers_rs::to_in_memory_filesystem(&root);
    let initial_files = filesystem.files();

    let config_path = ["gild.toml", "gleam.toml"]
        .into_iter()
        .map(|name| root.join(name))
        .find(|path| path.is_file())
        .expect("a project file");
    let toml = std::fs::read_to_string(config_path).unwrap();
    let config: PackageConfig = toml::from_str(&toml).unwrap();
    let warnings = VectorWarningEmitterIO::default();
    let telemetry: &'static dyn Telemetry = &NullTelemetry;

    let options = Options {
        mode,
        target: None,
        compile: Compile::All,
        codegen: Codegen::All,
        warnings_as_errors: false,
        root_target_support: TargetSupport::Enforced,
        no_print_progress: true,
    };

    let compiler = ProjectCompiler::new(
        config,
        options,
        vec![],
        telemetry,
        Rc::new(warnings.clone()),
        ProjectPaths::new(root),
        filesystem.clone(),
    );

    compiler.compile().unwrap();

    for path in initial_files {
        if filesystem.is_file(&path) {
            filesystem.delete_file(&path).unwrap();
        }
    }
    let files = filesystem.into_contents();
    let warnings = warnings.take();
    test_helpers_rs::TestCompileOutput { files, warnings }.as_overview_text()
}

#[cfg(test)]
mod path_dependency_tests {
    use super::*;
    use gleam_core::{
        io::memory::InMemoryFileSystem,
        manifest::{ManifestPackage, ManifestPackageSource},
    };
    use hexpm::version::Version;

    /// Compiles a root package that imports a path dependency whose project
    /// file is `dependency_config_file` and whose module is `dep.gild`.
    fn compile_with_dependency_config(dependency_config_file: &str) -> Vec<Utf8PathBuf> {
        let root = Utf8PathBuf::from("/app");
        let dependency = root.join("dep");
        let filesystem = InMemoryFileSystem::new();
        let write = |path: Utf8PathBuf, text: &str| filesystem.write(&path, text).unwrap();
        write(
            root.join("gild.toml"),
            "name = \"app\"\nversion = \"1.0.0\"\n\n[dependencies]\ndep = { path = \"dep\" }\n",
        );
        write(
            root.join("src/app.gild"),
            "import dep\npub fn main() { dep.answer() }",
        );
        write(
            dependency.join(dependency_config_file),
            "name = \"dep\"\nversion = \"1.0.0\"\n",
        );
        write(dependency.join("src/dep.gild"), "pub fn answer() { 42 }");

        let package = ManifestPackage {
            name: "dep".into(),
            version: Version::new(1, 0, 0),
            build_tools: vec!["gleam".into()],
            otp_app: None,
            requirements: vec![],
            source: ManifestPackageSource::Local {
                path: Utf8PathBuf::from("dep"),
            },
        };
        let config: PackageConfig =
            toml::from_str(&filesystem.read(&root.join("gild.toml")).unwrap()).unwrap();
        let telemetry: &'static dyn Telemetry = &NullTelemetry;
        let compiler = ProjectCompiler::new(
            config,
            Options {
                mode: Mode::Dev,
                target: None,
                compile: Compile::All,
                codegen: Codegen::All,
                warnings_as_errors: false,
                root_target_support: TargetSupport::Enforced,
                no_print_progress: true,
            },
            vec![package],
            telemetry,
            Rc::new(VectorWarningEmitterIO::default()),
            ProjectPaths::new(root),
            filesystem.clone(),
        );
        compiler.compile().expect("compiles");
        filesystem.files()
    }

    #[test]
    fn path_dependency_with_gild_toml() {
        let files = compile_with_dependency_config("gild.toml");
        assert!(
            files.iter().any(|path| path.ends_with("dep/dep.mjs")),
            "{files:?}"
        );
    }

    #[test]
    fn path_dependency_with_gleam_toml() {
        let files = compile_with_dependency_config("gleam.toml");
        assert!(
            files.iter().any(|path| path.ends_with("dep/dep.mjs")),
            "{files:?}"
        );
    }
}
