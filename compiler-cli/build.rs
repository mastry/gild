// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! Embeds the packages in `stdlib/` into the binary. See `src/bundled.rs`.

use std::{
    collections::hash_map::DefaultHasher,
    fmt::Write as _,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let stdlib = manifest_dir.join("../stdlib");
    println!("cargo:rerun-if-changed={}", stdlib.display());

    let mut packages: Vec<PathBuf> = fs::read_dir(&stdlib)
        .expect("read stdlib directory")
        .map(|entry| entry.expect("stdlib entry").path())
        .filter(|path| path.join("gleam.toml").is_file())
        .collect();
    packages.sort();

    let mut out = String::from("pub static PACKAGES: &[BundledPackage] = &[\n");
    for package in &packages {
        let name = package
            .file_name()
            .and_then(|name| name.to_str())
            .expect("package directory name");

        let mut files = vec![package.join("gleam.toml")];
        let licence = package.join("LICENCE");
        if licence.is_file() {
            files.push(licence);
        }
        collect_files(&package.join("src"), &mut files);
        files.sort();

        let mut hasher = DefaultHasher::new();
        let mut entries = String::new();
        for file in &files {
            println!("cargo:rerun-if-changed={}", file.display());
            let relative = file
                .strip_prefix(package)
                .expect("file inside package")
                .to_str()
                .expect("utf-8 path")
                .replace('\\', "/");
            relative.hash(&mut hasher);
            fs::read(file).expect("read bundled file").hash(&mut hasher);
            let absolute = fs::canonicalize(file).expect("canonical path");
            writeln!(
                entries,
                "        ({relative:?}, include_bytes!({:?})),",
                absolute.to_str().expect("utf-8 path")
            )
            .expect("write to string");
        }

        writeln!(
            out,
            "    BundledPackage {{\n        name: {name:?},\n        hash: \"{:016x}\",\n        files: &[\n{entries}        ],\n    }},",
            hasher.finish()
        )
        .expect("write to string");
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("out dir"));
    fs::write(out_dir.join("bundled_packages.rs"), out).expect("write bundled_packages.rs");
}

fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}
