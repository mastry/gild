// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! Type checking `async fn` and `await` isn't implemented yet, so they are
//! rejected with a clear error instead of compiling as synchronous code.
//! Replaced by real tests when async/await is type checked (phase 5b).

use crate::assert_js_module_error;

#[test]
fn async_module_function_is_not_supported_yet() {
    assert_js_module_error!("pub async fn main() { 1 }");
}

#[test]
fn async_anonymous_function_is_not_supported_yet() {
    assert_js_module_error!("pub fn main() { async fn() { 1 } }");
}

#[test]
fn async_function_passed_as_argument_is_not_supported_yet() {
    assert_js_module_error!(
        "fn apply(f: fn() -> a) -> a { f() }
pub fn main() { apply(async fn() { 1 }) }"
    );
}
