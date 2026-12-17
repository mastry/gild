//// Working with promises that come from JavaScript.

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/js_error.{type JsError}

/// Converts a promise from JavaScript, which may reject, into a `Promise`
/// that never rejects. A fulfilled value becomes `Ok`, and the reason for a
/// rejection becomes `Error`. Inspect the reason with `gild/js_error`.
///
/// Use `from_js` for a promise you already have. When calling the
/// JavaScript function that makes the promise, use `try_js`, which also
/// catches a throw before the promise exists.
///
/// ```gleam
/// pub fn wait(pending: JsPromise(Nil)) -> Promise(Result(Nil, JsError)) {
///   promise.from_js(pending)
/// }
/// ```
///
@external(javascript, "./promise_ffi.mjs", "from_js")
pub fn from_js(promise: JsPromise(a)) -> Promise(Result(a, JsError))

/// Calls a JavaScript function that returns a promise, and turns every way it
/// can fail into `Error`: a throw before the promise exists (a missing
/// method, an invalid argument) as well as a rejection. Like `from_js`, the
/// result never rejects. The function is called right away.
///
/// The FFI function can then return its promise without a `try`/`catch`:
///
/// ```gleam
/// @external(javascript, "./ffi.mjs", "first")
/// fn first_raw(statement: Statement) -> JsPromise(Row)
///
/// pub fn first(statement: Statement) -> Promise(Result(Row, JsError)) {
///   promise.try_js(fn() { first_raw(statement) })
/// }
/// ```
///
/// Crashes from Gleam code, such as `panic`, `todo`, `assert` or a failed
/// `let assert`, are not caught: the returned promise rejects.
pub async fn try_js(run: fn() -> JsPromise(a)) -> Result(a, JsError) {
  case js_error.try(run) {
    Ok(pending) -> await from_js(pending)
    Error(error) -> Error(error)
  }
}
