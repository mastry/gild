//// Working with promises that come from JavaScript.

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import rscript/js_error.{type JsError}

/// Converts a promise from JavaScript, which may reject, into a `Promise`
/// that never rejects. A fulfilled value becomes `Ok`, and the reason for a
/// rejection becomes `Error`. Inspect the reason with `rscript/js_error`.
///
/// ```gleam
/// @external(javascript, "./ffi.mjs", "fetch")
/// fn fetch_raw(url: String) -> JsPromise(Response)
///
/// pub fn fetch(url: String) -> Promise(Result(Response, JsError)) {
///   promise.from_js(fetch_raw(url))
/// }
/// ```
///
@external(javascript, "./promise_ffi.mjs", "from_js")
pub fn from_js(promise: JsPromise(a)) -> Promise(Result(a, JsError))
