// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2020 The Gleam contributors

use crate::{
    CompilePackage, config,
    fs::{self, ConsoleWarningEmitter, ProjectIO},
};
use camino::Utf8Path;
use ecow::EcoString;
use gleam_core::{
    Error, Result,
    build::{Mode, NullTelemetry, PackageCompiler, StaleTracker, TargetCodegenConfiguration},
    error::{FileIoAction, FileIoCause, FileKind},
    metadata,
    paths::{self, ProjectPaths},
    type_::ModuleInterface,
    uid::UniqueIdGenerator,
    warning::WarningEmitter,
};
use std::{collections::HashSet, rc::Rc};

pub fn command(options: CompilePackage) -> Result<()> {
    let ids = UniqueIdGenerator::new();
    let mut type_manifests = load_libraries(&ids, &options.libraries_directory)?;
    let mut defined_modules = imbl::HashMap::new();
    let warnings = WarningEmitter::new(Rc::new(ConsoleWarningEmitter));
    let paths = ProjectPaths::new(options.package_directory.clone());
    let config = config::read(paths.root_config())?;

    let io = ProjectIO::new();
    let mode = if options.no_dev {
        Mode::Prod
    } else {
        Mode::Dev
    };
    let _ = options.target.ensure_supported()?;
    let target = TargetCodegenConfiguration::JavaScript {
        emit_typescript_definitions: false,
        emit_source_maps: false,
        prelude_location: options
            .javascript_prelude
            .ok_or_else(|| Error::JavaScriptPreludeRequired)?,
    };

    tracing::info!("Compiling package");

    let mut compiler = PackageCompiler::new(
        &config,
        mode,
        &options.package_directory,
        &options.output_directory,
        &options.libraries_directory,
        &target,
        ids,
        io,
    );
    compiler.write_entrypoint = false;
    compiler.write_metadata = true;
    compiler
        .compile(
            &warnings,
            &mut type_manifests,
            &mut defined_modules,
            &mut StaleTracker::default(),
            &mut HashSet::new(),
            &NullTelemetry,
        )
        .into_result()
        .map(|_| ())
}

fn load_libraries(
    ids: &UniqueIdGenerator,
    lib: &Utf8Path,
) -> Result<imbl::HashMap<EcoString, ModuleInterface>> {
    tracing::info!("Reading precompiled module metadata files");
    let mut manifests = imbl::HashMap::new();
    for lib in fs::read_dir(lib)?.filter_map(Result::ok) {
        let path = lib.path().join(paths::ARTEFACT_DIRECTORY_NAME);
        if !path.is_dir() {
            continue;
        }
        for module in fs::module_caches_paths(path)? {
            let bytes = fs::read_bytes(module.clone())?;
            let module = match metadata::decode(&bytes, ids.clone()) {
                Some(module) => module,
                None => {
                    return Err(Error::FileIo {
                        kind: FileKind::File,
                        action: FileIoAction::Parse,
                        path: module,
                        cause: FileIoCause::CacheMetadataFormatIncorrect,
                    });
                }
            };
            let _ = manifests.insert(module.name.clone(), module);
        }
    }

    Ok(manifests)
}
