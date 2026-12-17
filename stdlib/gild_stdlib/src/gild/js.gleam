//// JavaScript values that the Gleam standard library has no way to make.
////
//// JavaScript has two "nothing" values, `undefined` and `null`.
//// `dynamic.nil()` is `undefined`. Most JavaScript code treats the two the
//// same, but some APIs don't. Cloudflare D1's `bind`, for example, takes
//// `null` for SQL NULL and rejects `undefined`. Use `null` when binding an
//// API like that.
////
//// ```gleam
//// import gild/js
//// import gleam/dynamic.{type Dynamic}
////
//// @external(javascript, "./ffi.mjs", "bind")
//// fn bind(statement: Statement, values: List(Dynamic)) -> Statement
////
//// pub fn revoke(statement: Statement, id: Int) -> Statement {
////   bind(statement, [js.null(), dynamic.int(id)])
//// }
//// ```

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gleam/dynamic.{type Dynamic}

/// JavaScript's `null`. This is not `dynamic.nil()`, which is `undefined`.
///
/// Decoding it with `decode.optional` gives `None`, as it does for
/// `undefined`.
@external(javascript, "./js_ffi.mjs", "null_")
pub fn null() -> Dynamic
