// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2022 The Gleam contributors

use super::NativeFileCopier;
use crate::io::{FileSystemWriter, memory::InMemoryFileSystem};
use std::{
    collections::HashMap,
    sync::OnceLock,
    time::{Duration, UNIX_EPOCH},
};

use camino::{Utf8Path, Utf8PathBuf};

fn root() -> &'static Utf8PathBuf {
    static ROOT: OnceLock<Utf8PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| Utf8PathBuf::from("/").to_owned())
}

fn root_out() -> &'static Utf8PathBuf {
    static OUT: OnceLock<Utf8PathBuf> = OnceLock::new();
    OUT.get_or_init(|| Utf8PathBuf::from("/out"))
}

#[test]
fn javascript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.js"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.js"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.js"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn javascript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.js"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.js"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.js"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn javascript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.js"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.js"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.js"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mjavascript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mjavascript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mjavascript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn cjavascript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.cjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.cjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn cjavascript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.cjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.cjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn cjavascript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.cjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.cjs"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cjs"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn javascriptx_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.jsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.jsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.jsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn javascriptx_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.jsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.jsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.jsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn javascriptx_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.jsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.jsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.jsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.ts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.ts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.ts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.ts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.ts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.ts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.ts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.ts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.ts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mtypescript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.mts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.mts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mtypescript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.mts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.mts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn mtypescript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.mts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.mts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.mts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn ctypescript_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.cts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.cts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn ctypescript_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.cts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.cts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn ctypescript_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.cts"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.cts"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.cts"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescriptx_files_are_copied_from_src() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.tsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.tsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.tsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescriptx_files_are_copied_from_test() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/wibble.tsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/wibble.tsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.tsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn typescriptx_files_are_copied_from_dev() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/wibble.tsx"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/wibble.tsx"), "1".into()),
            (Utf8PathBuf::from("/out/wibble.tsx"), "1".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn all_javascript_files_are_copied_from_src_subfolders() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/abc/def/wibble.mjs"), "1")
        .unwrap();
    fs.write(&Utf8Path::new("/src/abc/ghi/wibble.js"), "2")
        .unwrap();
    fs.write(&Utf8Path::new("/src/abc/jkl/wibble.cjs"), "3")
        .unwrap();
    fs.write(&Utf8Path::new("/src/abc/jkl/wibble.jsx"), "4")
        .unwrap();
    fs.write(&Utf8Path::new("/src/def/wobble.ts"), "5").unwrap();
    fs.write(&Utf8Path::new("/src/def/wobble.mts"), "6")
        .unwrap();
    fs.write(&Utf8Path::new("/src/def/wobble.cts"), "7")
        .unwrap();
    fs.write(&Utf8Path::new("/src/def/wobble.tsx"), "8")
        .unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/src/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/out/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/src/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/out/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/src/abc/jkl/wibble.jsx"), "4".into()),
            (Utf8PathBuf::from("/out/abc/jkl/wibble.jsx"), "4".into()),
            (Utf8PathBuf::from("/src/def/wobble.ts"), "5".into()),
            (Utf8PathBuf::from("/out/def/wobble.ts"), "5".into()),
            (Utf8PathBuf::from("/src/def/wobble.mts"), "6".into()),
            (Utf8PathBuf::from("/out/def/wobble.mts"), "6".into()),
            (Utf8PathBuf::from("/src/def/wobble.cts"), "7".into()),
            (Utf8PathBuf::from("/out/def/wobble.cts"), "7".into()),
            (Utf8PathBuf::from("/src/def/wobble.tsx"), "8".into()),
            (Utf8PathBuf::from("/out/def/wobble.tsx"), "8".into()),
        ]),
        fs.into_contents(),
    );
}

#[test]
fn all_javascript_files_are_copied_from_test_subfolders() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/test/abc/def/wibble.mjs"), "1")
        .unwrap();
    fs.write(&Utf8Path::new("/test/abc/ghi/wibble.js"), "2")
        .unwrap();
    fs.write(&Utf8Path::new("/test/abc/jkl/wibble.cjs"), "3")
        .unwrap();
    fs.write(&Utf8Path::new("/test/abc/jkl/wibble.jsx"), "4")
        .unwrap();
    fs.write(&Utf8Path::new("/test/def/wobble.ts"), "5")
        .unwrap();
    fs.write(&Utf8Path::new("/test/def/wobble.mts"), "6")
        .unwrap();
    fs.write(&Utf8Path::new("/test/def/wobble.cts"), "7")
        .unwrap();
    fs.write(&Utf8Path::new("/test/def/wobble.tsx"), "8")
        .unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/test/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/test/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/out/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/test/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/out/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/test/abc/jkl/wibble.jsx"), "4".into()),
            (Utf8PathBuf::from("/out/abc/jkl/wibble.jsx"), "4".into()),
            (Utf8PathBuf::from("/test/def/wobble.ts"), "5".into()),
            (Utf8PathBuf::from("/out/def/wobble.ts"), "5".into()),
            (Utf8PathBuf::from("/test/def/wobble.mts"), "6".into()),
            (Utf8PathBuf::from("/out/def/wobble.mts"), "6".into()),
            (Utf8PathBuf::from("/test/def/wobble.cts"), "7".into()),
            (Utf8PathBuf::from("/out/def/wobble.cts"), "7".into()),
            (Utf8PathBuf::from("/test/def/wobble.tsx"), "8".into()),
            (Utf8PathBuf::from("/out/def/wobble.tsx"), "8".into()),
        ]),
        fs.into_contents(),
    );
}

#[test]
fn all_javascript_files_are_copied_from_dev_subfolders() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/dev/abc/def/wibble.mjs"), "1")
        .unwrap();
    fs.write(&Utf8Path::new("/dev/abc/ghi/wibble.js"), "2")
        .unwrap();
    fs.write(&Utf8Path::new("/dev/abc/jkl/wibble.cjs"), "3")
        .unwrap();
    fs.write(&Utf8Path::new("/dev/def/wobble.ts"), "4").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/dev/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/out/abc/def/wibble.mjs"), "1".into()),
            (Utf8PathBuf::from("/dev/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/out/abc/ghi/wibble.js"), "2".into()),
            (Utf8PathBuf::from("/dev/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/out/abc/jkl/wibble.cjs"), "3".into()),
            (Utf8PathBuf::from("/dev/def/wobble.ts"), "4".into()),
            (Utf8PathBuf::from("/out/def/wobble.ts"), "4".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn other_files_are_ignored() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.cpp"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([(Utf8PathBuf::from("/src/wibble.cpp"), "1".into())]),
        fs.into_contents(),
    );
}

#[test]
fn files_do_not_get_copied_if_there_already_is_a_new_version() {
    let fs = InMemoryFileSystem::new();
    let out = Utf8Path::new("/out/wibble.mjs");
    let src = Utf8Path::new("/src/wibble.mjs");
    fs.write(&out, "in-out").unwrap();
    fs.write(&src, "in-src").unwrap();
    fs.set_modification_time(&out, UNIX_EPOCH + Duration::from_secs(1));
    fs.set_modification_time(&src, UNIX_EPOCH);

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.mjs"), "in-src".into()),
            (Utf8PathBuf::from("/out/wibble.mjs"), "in-out".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn files_get_copied_if_the_previously_copied_version_is_older() {
    let fs = InMemoryFileSystem::new();
    let out = Utf8Path::new("/out/wibble.mjs");
    let src = Utf8Path::new("/src/wibble.mjs");
    fs.write(&out, "in-out").unwrap();
    fs.write(&src, "in-src").unwrap();
    fs.set_modification_time(&out, UNIX_EPOCH);
    fs.set_modification_time(&src, UNIX_EPOCH + Duration::from_secs(1));

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.mjs"), "in-src".into()),
            (Utf8PathBuf::from("/out/wibble.mjs"), "in-src".into())
        ]),
        fs.into_contents(),
    );
}

#[test]
fn duplicate_native_files_result_in_an_error() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.mjs"), "1").unwrap();
    fs.write(&Utf8Path::new("/test/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    assert!(copier.run().is_err());
}

#[test]
fn conflicting_gleam_and_javascript_modules_result_in_an_error() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.gleam"), "1").unwrap();
    fs.write(&Utf8Path::new("/src/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    assert!(copier.run().is_err());
}

#[test]
fn mjs_conflicting_with_gild_module() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.gild"), "1").unwrap();
    fs.write(&Utf8Path::new("/src/wibble.mjs"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    match copier.run() {
        Err(crate::Error::ClashingGleamModuleAndNativeFileName {
            module,
            gleam_file,
            native_file,
        }) => {
            assert_eq!(module, "wibble");
            assert_eq!(gleam_file, Utf8PathBuf::from("wibble.gild"));
            assert_eq!(native_file, Utf8PathBuf::from("wibble.mjs"));
        }
        other => panic!("expected a clashing module error, got {other:?}"),
    }
}

#[test]
fn differently_nested_gleam_and_javascript_modules_with_same_name_are_ok() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/a/b/c/wibble.gleam"), "1")
        .unwrap();
    fs.write(&Utf8Path::new("/src/d/e/wibble.mjs"), "1")
        .unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    assert!(copier.run().is_ok());
}

#[test]
fn erlang_and_elixir_files_are_not_copied() {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new("/src/wibble.erl"), "1").unwrap();
    fs.write(&Utf8Path::new("/src/wibble.hrl"), "1").unwrap();
    fs.write(&Utf8Path::new("/src/wobble.ex"), "1").unwrap();

    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();

    assert_eq!(
        HashMap::from([
            (Utf8PathBuf::from("/src/wibble.erl"), "1".into()),
            (Utf8PathBuf::from("/src/wibble.hrl"), "1".into()),
            (Utf8PathBuf::from("/src/wobble.ex"), "1".into()),
        ]),
        fs.into_contents(),
    );
}

fn copied(source_path: &str, source: &str, out_path: &str) -> String {
    let fs = InMemoryFileSystem::new();
    fs.write(&Utf8Path::new(source_path), source).unwrap();
    let copier = NativeFileCopier::new(fs.clone(), root(), root_out());
    copier.run().unwrap();
    let bytes = fs
        .into_contents()
        .remove(&Utf8PathBuf::from(out_path))
        .expect("copied file");
    String::from_utf8(bytes.as_bytes().to_vec()).expect("text")
}

#[test]
fn gild_prelude_import_is_rewritten_at_the_top_level() {
    assert_eq!(
        copied(
            "/src/ffi.mjs",
            "import { Result$Ok } from \"#gild/prelude\";\n",
            "/out/ffi.mjs"
        ),
        "import { Result$Ok } from \"./gleam.mjs\";\n"
    );
}

#[test]
fn gild_prelude_import_is_rewritten_in_a_subdirectory() {
    assert_eq!(
        copied(
            "/src/a/b/ffi.mjs",
            "import { toList } from '#gild/prelude';\n",
            "/out/a/b/ffi.mjs"
        ),
        "import { toList } from '../../gleam.mjs';\n"
    );
}

#[test]
fn gild_option_import_is_rewritten() {
    assert_eq!(
        copied(
            "/src/a/ffi.mjs",
            "import { Option$Some } from \"#gild/option\";\n",
            "/out/a/ffi.mjs"
        ),
        "import { Option$Some } from \"../../gleam_stdlib/gleam/option.mjs\";\n"
    );
}

#[test]
fn gild_imports_are_rewritten_in_test_files() {
    assert_eq!(
        copied(
            "/test/x/ffi.js",
            "export { Result$Ok } from \"#gild/prelude\";\nconst m = await import(\"#gild/option\");\n",
            "/out/x/ffi.js"
        ),
        "export { Result$Ok } from \"../gleam.mjs\";\nconst m = await import(\"../../gleam_stdlib/gleam/option.mjs\");\n"
    );
}

#[test]
fn other_text_is_left_alone() {
    let source = "// see #gild/prelude\nconst s = \"#gild/prelude/x\";\n";
    assert_eq!(copied("/src/ffi.mjs", source, "/out/ffi.mjs"), source);
}
