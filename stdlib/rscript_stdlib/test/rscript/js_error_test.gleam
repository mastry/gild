// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import gleam/dynamic/decode
import gleam/int
import gleam/option.{None, Some}
import gleam/string
import rscript/js_error.{type JsError}

@external(javascript, "./js_error_test_ffi.mjs", "thrown_error")
fn thrown_error(message: String) -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_type_error")
fn thrown_type_error(message: String) -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_string")
fn thrown_string(text: String) -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_number")
fn thrown_number(n: Int) -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_null")
fn thrown_null() -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_undefined")
fn thrown_undefined() -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_bare_object")
fn thrown_bare_object() -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_with_cause")
fn thrown_with_cause(message: String, cause: String) -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_abort")
fn thrown_abort() -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "thrown_hostile")
fn thrown_hostile() -> JsError

@external(javascript, "./js_error_test_ffi.mjs", "throws_type_error")
fn throws_type_error(message: String) -> Int

@external(javascript, "./js_error_test_ffi.mjs", "escapes")
fn escapes(run: fn() -> a) -> Bool

pub fn error_object_test() {
  let error = thrown_error("boom")
  assert js_error.message(error) == "boom"
  assert js_error.name(error) == "Error"
  let assert Some(stack) = js_error.stack(error)
  assert string.contains(stack, "boom")
  assert js_error.cause(error) == None
}

pub fn error_subclass_test() {
  assert js_error.name(thrown_type_error("bad")) == "TypeError"
}

pub fn dom_exception_test() {
  let error = thrown_abort()
  assert js_error.name(error) == "AbortError"
  assert js_error.message(error) == "stopped"
}

pub fn cause_test() {
  let assert Some(cause) = js_error.cause(thrown_with_cause("outer", "inner"))
  assert js_error.message(cause) == "inner"
}

pub fn thrown_string_test() {
  let error = thrown_string("plain")
  assert js_error.message(error) == "plain"
  assert js_error.name(error) == "string"
  assert js_error.stack(error) == None
  assert js_error.cause(error) == None
}

pub fn thrown_number_test() {
  let error = thrown_number(42)
  assert js_error.message(error) == "42"
  assert js_error.name(error) == "number"
}

pub fn thrown_null_and_undefined_test() {
  assert js_error.message(thrown_null()) == "null"
  assert js_error.name(thrown_null()) == "null"
  assert js_error.message(thrown_undefined()) == "undefined"
  assert js_error.name(thrown_undefined()) == "undefined"
}

pub fn object_without_to_string_test() {
  let error = thrown_bare_object()
  assert js_error.message(error) == "[object Object]"
  assert js_error.name(error) == "object"
}

pub fn properties_that_throw_test() {
  let error = thrown_hostile()
  assert js_error.message(error) == "[object Object]"
  assert js_error.name(error) == "object"
  assert js_error.stack(error) == None
}

pub fn dynamic_round_trip_test() {
  let error = thrown_string("plain")
  assert decode.run(js_error.to_dynamic(error), decode.string) == Ok("plain")
  let again = js_error.from_dynamic(js_error.to_dynamic(error))
  assert js_error.message(again) == "plain"
}

pub fn try_returns_the_value_test() {
  assert js_error.try(fn() { 1 + 1 }) == Ok(2)
}

pub fn try_catches_a_javascript_throw_test() {
  let assert Error(error) = js_error.try(fn() { throws_type_error("nope") })
  assert js_error.name(error) == "TypeError"
  assert js_error.message(error) == "nope"
}

pub fn try_lets_a_panic_through_test() {
  assert escapes(fn() { js_error.try(fn() { panic as "crash" }) })
}

pub fn try_lets_a_failed_let_assert_through_test() {
  assert escapes(fn() {
    js_error.try(fn() {
      let assert Ok(x) = int.parse("not a number")
      x
    })
  })
}
