//// Errors from JavaScript: the reason a promise rejected, or a value that
//// JavaScript code threw.
////
//// JavaScript can throw any value, not only `Error` objects, so every
//// function here gives a useful answer for any value.
////
//// ```gleam
//// import gleam/result
//// import rscript/js_error.{type JsError}
//// import rscript/promise
////
//// @external(javascript, "./ffi.mjs", "fetchText")
//// fn fetch_text(url: String) -> JsPromise(String)
////
//// pub async fn load(url: String) -> Result(String, String) {
////   await promise.from_js(fetch_text(url))
////   |> result.map_error(describe)
//// }
////
//// fn describe(error: JsError) -> String {
////   case js_error.name(error) {
////     "AbortError" -> "cancelled"
////     _ -> js_error.message(error)
////   }
//// }
//// ```

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import gleam/dynamic.{type Dynamic}
import gleam/option.{type Option}

/// A value JavaScript threw or rejected a promise with. At runtime it is that
/// value itself.
pub type JsError

/// The error's message: its `message` property when that's a string, as it
/// is for `Error` objects, otherwise the value converted to a string.
@external(javascript, "./js_error_ffi.mjs", "message")
pub fn message(error: JsError) -> String

/// The kind of error: its `name` property when that's a string, such as
/// `"TypeError"`, `"SyntaxError"` or `"AbortError"`. For other values it's
/// the JavaScript `typeof` the value (`"string"`, `"number"`, `"object"`,
/// ...), or `"null"`.
@external(javascript, "./js_error_ffi.mjs", "name")
pub fn name(error: JsError) -> String

/// The stack trace, if the error has one.
pub fn stack(error: JsError) -> Option(String) {
  option.from_result(stack_raw(error))
}

/// The error that caused this one, if it has a `cause` property.
pub fn cause(error: JsError) -> Option(JsError) {
  option.from_result(cause_raw(error))
}

/// The thrown value, to decode with `gleam/dynamic/decode`.
@external(javascript, "./js_error_ffi.mjs", "identity")
pub fn to_dynamic(error: JsError) -> Dynamic

/// Treat any value as a thrown value, for code that has a `Dynamic` from
/// JavaScript.
@external(javascript, "./js_error_ffi.mjs", "identity")
pub fn from_dynamic(value: Dynamic) -> JsError

/// Call a function and catch anything JavaScript throws while it runs, for
/// calling JavaScript functions that throw.
///
/// ```gleam
/// @external(javascript, "./ffi.mjs", "parseUrl")
/// fn parse_url(text: String) -> Url
///
/// pub fn url(text: String) -> Result(Url, js_error.JsError) {
///   js_error.try(fn() { parse_url(text) })
/// }
/// ```
///
/// Crashes from Gleam code, such as `panic`, `todo`, `assert` or a failed
/// `let assert`, are not caught. A promise the function returns is not
/// awaited, so its rejection isn't caught either: use `promise.from_js` for
/// that.
@external(javascript, "./js_error_ffi.mjs", "try_")
pub fn try(run: fn() -> a) -> Result(a, JsError)

@external(javascript, "./js_error_ffi.mjs", "stack")
fn stack_raw(error: JsError) -> Result(String, Nil)

@external(javascript, "./js_error_ffi.mjs", "cause")
fn cause_raw(error: JsError) -> Result(JsError, Nil)
