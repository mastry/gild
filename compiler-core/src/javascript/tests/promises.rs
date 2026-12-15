// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! TypeScript declarations for the built-in `Promise` and `JsPromise` types.

use crate::assert_ts_def;

#[test]
fn promise_typescript() {
    assert_ts_def!(
        r#"
@external(javascript, "./ffi.mjs", "resolve")
pub fn resolve(value: a) -> Promise(a)

@external(javascript, "./ffi.mjs", "nested")
pub fn nested() -> Promise(Promise(Int))
"#,
    );
}

#[test]
fn js_promise_typescript() {
    assert_ts_def!(
        r#"
@external(javascript, "./ffi.mjs", "fetch")
pub fn fetch(url: String) -> JsPromise(String)
"#,
    );
}
