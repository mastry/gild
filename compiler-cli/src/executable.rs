// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Writes `_gild/bin/<package>.mjs`, a launcher that calls the `main` function
//! of the package's main module. It is the file to run, or to give to a
//! JavaScript bundler. A package without a suitable `main` is a library and
//! has no launcher.

use camino::Utf8Path;
use gleam_core::{
    Result,
    build::{Built, Mode, Target},
    paths::ProjectPaths,
};

use crate::fs;

/// Brings the executables directory up to date with a full build of the root
/// package. The build owns the directory, so anything else in it is deleted.
///
/// Call this while holding the build lock.
pub fn update(paths: &ProjectPaths, built: &Built, mode: Mode, target: Target) -> Result<()> {
    let directory = paths.build_executables_directory();
    let name = &built.root_package.config.name;

    if !is_executable(built, target) {
        return fs::delete_directory(&directory);
    }

    let file_name = format!("{name}.mjs");
    delete_all_except(&directory, &file_name)?;

    let target = match target {
        Target::JavaScript => "javascript",
    };
    let launcher = format!(
        r#"import {{ main }} from "../{mode}/{target}/{name}/{name}.mjs";
main();
"#
    );

    // Bundlers watch this file, so leave it alone if it is already right.
    let path = directory.join(file_name);
    if path.is_file() && fs::read_bytes(&path)? == launcher.as_bytes() {
        return Ok(());
    }
    fs::write(&path, &launcher)
}

/// Whether the root package's main module is in `src` and has a `main` function
/// that can be run. One that can't be run isn't an error, as a library may use
/// the name for something else. `gild run` reports what is wrong with it.
fn is_executable(built: &Built, target: Target) -> bool {
    let name = &built.root_package.config.name;
    let in_src = built
        .module_interfaces
        .get(name)
        .is_some_and(|module| module.package == *name && module.origin.is_src());
    in_src && built.get_main_function(name, target).is_ok()
}

/// Deletes what is left from before the package was renamed.
fn delete_all_except(directory: &Utf8Path, file_name: &str) -> Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory)?.filter_map(std::result::Result::ok) {
        if entry.file_name() == file_name {
            continue;
        }
        // A link to a directory is not followed: only the link is deleted.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            fs::delete_directory(entry.path())?;
        } else {
            fs::delete_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashMap,
        time::{Duration, SystemTime},
    };

    use camino::Utf8PathBuf;
    use gleam_core::{
        analyse::TargetSupport,
        build::{Codegen, Compile, Options},
        manifest::Manifest,
    };
    use pretty_assertions::assert_eq;

    use super::*;

    const MAIN: &str = "pub fn main() { 1 }";

    const LAUNCHER: &str = r#"import { main } from "../dev/javascript/app/app.mjs";
main();
"#;

    struct Project {
        _directory: tempfile::TempDir,
        root: Utf8PathBuf,
    }

    impl Project {
        fn new(files: &[(&str, &str)]) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let root = Utf8PathBuf::from_path_buf(directory.path().to_path_buf()).unwrap();
            let project = Self {
                _directory: directory,
                root,
            };
            project.name("app");
            std::fs::create_dir(project.root.join("src")).unwrap();
            for (path, code) in files {
                project.write(path, code);
            }
            project
        }

        fn name(&self, name: &str) {
            self.write(
                "gild.toml",
                &format!("name = \"{name}\"\nversion = \"1.0.0\"\n"),
            );
        }

        fn write(&self, path: &str, text: &str) {
            fs::write(&self.root.join(path), text).unwrap();
        }

        fn build_with(&self, codegen: Codegen, compile: Compile) -> Result<Built> {
            crate::build::main(
                &ProjectPaths::new(self.root.clone()),
                Options {
                    root_target_support: TargetSupport::Enforced,
                    warnings_as_errors: false,
                    codegen,
                    compile,
                    mode: Mode::Dev,
                    target: None,
                    no_print_progress: true,
                },
                Manifest {
                    requirements: HashMap::new(),
                    packages: vec![],
                },
            )
        }

        fn build(&self) {
            let _ = self.build_with(Codegen::All, Compile::All).unwrap();
        }

        fn launcher_path(&self) -> Utf8PathBuf {
            self.root.join("_gild/bin/app.mjs")
        }

        fn launcher(&self) -> Option<String> {
            std::fs::read_to_string(self.launcher_path()).ok()
        }

        /// The names of everything in the executables directory.
        fn executables(&self) -> Vec<String> {
            let Ok(entries) = self.root.join("_gild/bin").read_dir_utf8() else {
                return vec![];
            };
            let mut names: Vec<_> = entries
                .map(|entry| entry.unwrap().file_name().to_string())
                .collect();
            names.sort();
            names
        }
    }

    fn assert_launcher(files: &[(&str, &str)]) {
        let project = Project::new(files);
        project.build();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }

    fn assert_no_launcher(files: &[(&str, &str)]) {
        let project = Project::new(files);
        project.build();
        assert_eq!(project.executables(), Vec::<String>::new());
    }

    #[test]
    fn main_gets_a_launcher() {
        assert_launcher(&[("src/app.gild", MAIN)]);
    }

    #[test]
    fn main_in_a_gleam_file_gets_a_launcher() {
        assert_launcher(&[("src/app.gleam", MAIN)]);
    }

    #[test]
    fn async_main_gets_a_launcher() {
        assert_launcher(&[("src/app.gild", "pub async fn main() { 1 }")]);
    }

    #[test]
    fn library_has_no_launcher() {
        assert_no_launcher(&[("src/other.gild", MAIN)]);
        assert_no_launcher(&[("src/app.gild", "pub fn wibble() { 1 }")]);
    }

    #[test]
    fn unsuitable_main_has_no_launcher() {
        assert_no_launcher(&[("src/app.gild", "fn main() { 1 }")]);
        assert_no_launcher(&[("src/app.gild", "pub fn main(x: Int) { x }")]);
        assert_no_launcher(&[("src/app.gild", "pub const main = 1")]);
    }

    #[test]
    fn main_in_test_or_dev_has_no_launcher() {
        assert_no_launcher(&[("test/app.gild", MAIN)]);
        assert_no_launcher(&[("dev/app.gild", MAIN)]);
    }

    #[test]
    fn launcher_survives_a_cached_build() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        project.build();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }

    #[test]
    fn cached_build_restores_a_deleted_launcher() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        std::fs::remove_file(project.launcher_path()).unwrap();
        project.build();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }

    #[test]
    fn unchanged_launcher_is_not_rewritten() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        let past = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        std::fs::File::options()
            .write(true)
            .open(project.launcher_path())
            .unwrap()
            .set_modified(past)
            .unwrap();
        project.build();
        let modified = std::fs::metadata(project.launcher_path())
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(modified, past);
    }

    #[test]
    fn edited_launcher_is_replaced() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        project.write("_gild/bin/app.mjs", "edited");
        project.build();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }

    #[test]
    fn removing_main_removes_the_launcher() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        assert_eq!(project.executables(), ["app.mjs"]);
        project.write("src/app.gild", "pub fn wibble() { 1234 }");
        project.build();
        assert_eq!(project.executables(), Vec::<String>::new());
    }

    #[test]
    fn renaming_the_package_removes_the_old_launcher() {
        let project = Project::new(&[("src/app.gild", MAIN), ("src/renamed.gild", MAIN)]);
        project.build();
        assert_eq!(project.executables(), ["app.mjs"]);
        project.name("renamed");
        project.build();
        assert_eq!(project.executables(), ["renamed.mjs"]);
    }

    #[test]
    fn failed_build_keeps_the_launcher() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        project.write("src/app.gild", "pub fn wibble() { 1 + \"\" }");
        assert!(project.build_with(Codegen::All, Compile::All).is_err());
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }

    #[test]
    fn partial_builds_keep_the_launcher() {
        let project = Project::new(&[("src/app.gild", MAIN)]);
        project.build();
        project.write("src/app.gild", "pub fn wibble() { 1234 }");
        // `gild check`
        let _ = project.build_with(Codegen::DepsOnly, Compile::All).unwrap();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
        // `gild run --module` with a dependency's module
        let _ = project.build_with(Codegen::All, Compile::DepsOnly).unwrap();
        assert_eq!(project.launcher().as_deref(), Some(LAUNCHER));
    }
}
