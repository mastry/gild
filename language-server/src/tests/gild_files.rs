// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gleam contributors

//! Language server behaviour for modules written in `.gild` files.

use lsp_types::{
    DefinitionParams, HoverParams, PartialResultParams, TextDocumentIdentifier,
    TextDocumentPositionParams, WorkDoneProgressParams,
};

use super::*;

type TestEngine = LanguageServerEngine<LanguageServerTestIO, LanguageServerTestIO>;

const APP_SRC: &str = "
import dep_mod

pub fn main() {
  dep_mod.answer() + 1
}
";

/// An engine with a root module `app.gild` that imports a `.gleam` module
/// from a path dependency.
fn engine_with_gild_app(app_src: &str) -> (TestEngine, TextDocumentPositionParams, Utf8PathBuf) {
    let io = LanguageServerTestIO::new();
    let mut engine = setup_engine(&io);
    add_path_dep(&mut engine, "dep");
    let _ = io.path_dep_module("dep", "dep_mod", "pub fn answer() { 42 }");

    let app_path = io.paths.src_directory().join("app.gild");
    io.module(&app_path, app_src);

    let uri = Url::from_file_path(app_path.clone()).unwrap();
    let params =
        TextDocumentPositionParams::new(TextDocumentIdentifier::new(uri), Position::new(4, 12));
    (engine, params, app_path)
}

#[test]
fn hover_in_gild_module() {
    let (mut engine, position, _) = engine_with_gild_app(APP_SRC);
    let _ = engine.compile_please();

    let response = engine.hover(HoverParams {
        text_document_position_params: position,
        work_done_progress_params: WorkDoneProgressParams::default(),
    });
    let hover = response
        .result
        .unwrap()
        .expect("hover for a value in a .gild module");
    let contents = hover::pretty_hover_contents(hover.contents);
    assert!(
        contents.contains("fn() -> Int"),
        "unexpected hover: {}",
        contents
    );
}

#[test]
fn goto_definition_from_gild_module_into_gleam_dependency() {
    let (mut engine, position, _) = engine_with_gild_app(APP_SRC);
    let _ = engine.compile_please();

    let response = engine.goto_definition(DefinitionParams {
        text_document_position_params: position,
        work_done_progress_params: WorkDoneProgressParams::default(),
        partial_result_params: PartialResultParams::default(),
    });
    let location = response
        .result
        .unwrap()
        .expect("a definition in the dependency");
    let path = location
        .uri
        .path_segments()
        .expect("a path")
        .map(|segment| segment.to_string())
        .collect::<Vec<_>>()
        .join("/");
    assert!(
        path.ends_with("dep/src/dep_mod.gleam"),
        "unexpected definition: {path}"
    );
}

#[test]
fn diagnostics_for_type_error_in_gild_module() {
    let (mut engine, _, app_path) = engine_with_gild_app("pub fn main() { 1 + \"x\" }");

    let response = engine.compile_please();
    let error = response.result.expect_err("a type error");
    let diagnostics = error.to_diagnostics();
    assert!(!diagnostics.is_empty());
    let locations: Vec<_> = diagnostics
        .iter()
        .filter_map(|d| d.location.as_ref())
        .map(|l| l.path.clone())
        .collect();
    assert_eq!(locations, vec![app_path]);
}
