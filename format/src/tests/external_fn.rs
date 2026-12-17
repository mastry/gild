// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2023 The Gleam contributors

use crate::{assert_format, assert_format_rewrite};

#[test]
fn no_body_erlang() {
    assert_format!(
        r#"@external(erlang, "one", "one")
fn one(x: Int) -> Int
"#
    );
}

#[test]
fn no_body_javascript() {
    assert_format!(
        r#"@external(javascript, "one", "one")
fn one(x: Int) -> Int
"#
    );
}

#[test]
fn no_body_body() {
    assert_format!(
        r#"@external(erlang, "two", "two")
@external(javascript, "one", "one")
fn one(x: Int) -> Int
"#
    );
}

#[test]
fn erlang() {
    assert_format!(
        r#"@external(erlang, "one", "one")
fn one(x: Int) -> Int {
  todo
}
"#
    );
}

#[test]
fn javascript() {
    assert_format!(
        r#"@external(javascript, "one", "one")
fn one(x: Int) -> Int {
  todo
}
"#
    );
}

#[test]
fn body() {
    assert_format!(
        r#"@external(erlang, "two", "two")
@external(javascript, "one", "one")
fn one(x: Int) -> Int {
  todo
}
"#
    );
}

// https://github.com/gleam-lang/gleam/issues/2259
#[test]
fn break_external_fn_arguments() {
    assert_format!(
        r#"@external(erlang, "ffi", "improper_list_append")
fn improper_list_append(
  a: item_a,
  b: item_b,
  c: improper_tail,
) -> List(anything)
"#
    );
}

// Bug found by Hayleigh
#[test]
fn long_long_external() {
    assert_format!(
        r#"@external(javascript, "./client-component.ffi.mjs", "register")
pub fn register(
  _app: App(WebComponent, Nil, model, msg),
  _name: String,
) -> Result(Nil, Error) {
  Error(NotABrowser)
}
"#
    );
}

#[test]
fn binding_method() {
    assert_format!(
        r#"@external(javascript, method: "prepare")
fn prepare(db: Db, sql: String) -> Statement
"#
    );
}

#[test]
fn binding_variadic() {
    assert_format!(
        r#"@external(javascript, method: "bind", variadic: True)
fn bind(statement: Statement, values: Array(Dynamic)) -> Statement
"#
    );
}

#[test]
fn binding_global() {
    assert_format!(
        r#"@external(javascript, global: "URL.createObjectURL")
pub fn create_object_url(blob: Blob) -> String
"#
    );
}

#[test]
fn binding_variadic_false_is_dropped() {
    assert_format_rewrite!(
        r#"@external(javascript, new: "Blob", variadic: False)
fn new_blob(parts: Array(String)) -> Blob
"#,
        r#"@external(javascript, new: "Blob")
fn new_blob(parts: Array(String)) -> Blob
"#
    );
}

#[test]
fn binding_trailing_comma() {
    assert_format_rewrite!(
        r#"@external(javascript, get: "results",)
fn results(result: D1Result) -> Array(Dynamic)
"#,
        r#"@external(javascript, get: "results")
fn results(result: D1Result) -> Array(Dynamic)
"#
    );
}
