//// JavaScript values that the Gleam standard library has no way to make, and
//// an unchecked cast for opaque JavaScript types.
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

/// The same value, with any type. Nothing is checked or converted.
///
/// Use it for opaque JavaScript types passed between bindings, such as a
/// binding from the Worker's `env` that is a D1 database. For anything else,
/// decode the value with `gleam/dynamic/decode`: a wrong type here isn't
/// caught, and fails later wherever the value is used.
@external(javascript, "./js_ffi.mjs", "identity")
pub fn unsafe_coerce(value: a) -> b
