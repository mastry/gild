// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2022 The Gleam contributors

use crate::fs;
use camino::Utf8PathBuf;
use gleam_core::{
    Result,
    analyse::TargetSupport,
    build::{Codegen, Compile, Mode, Options},
    docs, io,
    paths::ProjectPaths,
};

pub fn hex_tarball(paths: &ProjectPaths) -> Result<()> {
    let mut config = crate::config::root_config(paths)?;
    let data: Vec<u8> = crate::publish::build_hex_tarball(paths, &mut config)?;

    let path = paths.build_export_hex_tarball(&config.name, &config.version.to_string());
    fs::write_bytes(&path, &data)?;
    println!(
        "
Your hex tarball has been generated in {}.
",
        path
    );
    Ok(())
}

fn write_scoped_path_or_stdout(
    paths: &ProjectPaths,
    out: Option<Utf8PathBuf>,
    content: String,
) -> Result<()> {
    match out {
        Some(out) => {
            let out = io::OutputFile::text(out, content);
            fs::write_outputs_under(&[out], paths.root())?;
        }
        None => print!("{}", content),
    }
    Ok(())
}

fn write_path_or_stdout(out: Option<Utf8PathBuf>, content: &str) -> Result<()> {
    match out {
        Some(out) => {
            fs::write(&out, content)?;
        }
        None => print!("{}", content),
    }
    Ok(())
}

pub fn javascript_prelude(out: Option<Utf8PathBuf>) -> Result<()> {
    write_path_or_stdout(out, gleam_core::javascript::PRELUDE)
}

pub fn typescript_prelude(out: Option<Utf8PathBuf>) -> Result<()> {
    write_path_or_stdout(out, gleam_core::javascript::PRELUDE_TS_DEF)
}

pub fn package_interface(paths: &ProjectPaths, out: Option<Utf8PathBuf>) -> Result<()> {
    // Build the project
    let mut built = crate::build::main(
        paths,
        Options {
            mode: Mode::Prod,
            target: None,
            codegen: Codegen::None,
            compile: Compile::All,
            warnings_as_errors: false,
            root_target_support: TargetSupport::Enforced,
            no_print_progress: false,
        },
        crate::build::download_dependencies(paths, crate::cli::Reporter::new())?,
    )?;
    built.root_package.attach_doc_and_module_comments();
    let interface = docs::package_interface(&built.root_package, &built.module_interfaces);
    write_scoped_path_or_stdout(paths, out, interface)
}

pub fn package_information(paths: &ProjectPaths, out: Option<Utf8PathBuf>) -> Result<()> {
    let config = crate::config::root_config(paths)?;
    let information = docs::package_information_as_json(config);
    write_scoped_path_or_stdout(paths, out, information)
}
