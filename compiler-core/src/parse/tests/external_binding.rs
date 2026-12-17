// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! `@external(javascript, method: "name")` and the other binding forms, which
//! call JavaScript directly instead of importing a function from a file.

#[test]
fn external_binding_method() {
    assert_parse_module!(
        r#"@external(javascript, method: "prepare")
fn prepare(db: Db, sql: String) -> Statement"#
    );
}

#[test]
fn external_binding_variadic() {
    assert_parse_module!(
        r#"@external(javascript, method: "bind", variadic: True)
fn bind(statement: Statement, values: Array(Dynamic)) -> Statement"#
    );
}

#[test]
fn external_binding_get() {
    assert_parse_module!(
        r#"@external(javascript, get: "results")
fn results(result: D1Result) -> Array(Dynamic)"#
    );
}

#[test]
fn external_binding_set() {
    assert_parse_module!(
        r#"@external(javascript, set: "href")
fn set_href(anchor: Element, href: String) -> Nil"#
    );
}

#[test]
fn external_binding_new() {
    assert_parse_module!(
        r#"@external(javascript, new: "Blob")
fn new_blob(parts: Array(String)) -> Blob"#
    );
}

#[test]
fn external_binding_global() {
    assert_parse_module!(
        r#"@external(javascript, global: "URL.createObjectURL")
fn create_object_url(blob: Blob) -> String"#
    );
}

#[test]
fn external_binding_unknown_kind() {
    assert_module_error!(
        r#"@external(javascript, call: "f")
fn f() -> Nil"#
    );
}

#[test]
fn external_binding_variadic_on_get() {
    assert_module_error!(
        r#"@external(javascript, get: "x", variadic: True)
fn x(a: A) -> Int"#
    );
}

#[test]
fn external_binding_and_module_form() {
    assert_module_error!(
        r#"@external(javascript, "./ffi.mjs", "f")
@external(javascript, method: "f")
fn f(a: A) -> Nil"#
    );
}

#[test]
fn external_binding_on_custom_type() {
    assert_module_error!(
        r#"@external(javascript, method: "f")
pub type Thing"#
    );
}
