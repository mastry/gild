// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! `Promise` and `JsPromise` are built-in prelude types added by this fork.

use crate::{assert_js_module_error, assert_js_module_infer};

#[test]
fn promise_is_in_the_prelude() {
    assert_js_module_infer!(
        r#"
@external(javascript, "./ffi.mjs", "resolve")
pub fn resolve(value: a) -> Promise(a)
"#,
        vec![("resolve", "fn(a) -> Promise(a)")],
    );
}

#[test]
fn js_promise_is_in_the_prelude() {
    assert_js_module_infer!(
        r#"
@external(javascript, "./ffi.mjs", "fetch")
pub fn fetch(url: String) -> JsPromise(String)
"#,
        vec![("fetch", "fn(String) -> JsPromise(String)")],
    );
}

#[test]
fn nested_promise() {
    assert_js_module_infer!(
        r#"
@external(javascript, "./ffi.mjs", "resolve")
fn resolve(value: a) -> Promise(a)

pub fn nested() {
  resolve(resolve(1))
}
"#,
        vec![("nested", "fn() -> Promise(Promise(Int))")],
    );
}

#[test]
fn js_promise_is_not_a_promise() {
    assert_js_module_error!(
        r#"
@external(javascript, "./ffi.mjs", "fetch")
fn fetch() -> JsPromise(Int)

pub fn main() -> Promise(Int) {
  fetch()
}
"#
    );
}

#[test]
fn user_defined_promise_type_shadows_prelude() {
    assert_js_module_infer!(
        r#"
pub type Promise {
  Kept
  Broken
}

pub fn keep() -> Promise {
  Kept
}
"#,
        vec![
            ("Broken", "Promise"),
            ("Kept", "Promise"),
            ("keep", "fn() -> Promise")
        ],
    );
}
