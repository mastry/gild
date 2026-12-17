// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/js
import gleam/dynamic.{type Dynamic}
import gleam/dynamic/decode
import gleam/option.{None}

@external(javascript, "./js_test_ffi.mjs", "is_null")
fn is_null(value: Dynamic) -> Bool

@external(javascript, "./js_test_ffi.mjs", "is_undefined")
fn is_undefined(value: Dynamic) -> Bool

pub fn null_is_null_test() {
  assert is_null(js.null())
  assert !is_undefined(js.null())
}

pub fn nil_is_undefined_not_null_test() {
  assert is_undefined(dynamic.nil())
  assert !is_null(dynamic.nil())
}

pub fn null_decodes_as_none_test() {
  assert decode.run(js.null(), decode.optional(decode.int)) == Ok(None)
}

pub fn null_classifies_as_nil_test() {
  assert dynamic.classify(js.null()) == "Nil"
}
