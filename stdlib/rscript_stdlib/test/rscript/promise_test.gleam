// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import gleam/dynamic/decode
import rscript/js_error
import rscript/promise

// Test helpers. `await` doesn't exist yet, so these read a promise's value
// through FFI. gleeunit waits for a test that returns a JavaScript promise.

@external(javascript, "./promise_test_ffi.mjs", "js_resolve")
fn js_resolve(value: a) -> JsPromise(a)

@external(javascript, "./promise_test_ffi.mjs", "js_reject")
fn js_reject(reason: String) -> JsPromise(a)

@external(javascript, "./promise_test_ffi.mjs", "then")
fn then(promise: Promise(a), callback: fn(a) -> Nil) -> Promise(Nil)

@external(javascript, "./promise_test_ffi.mjs", "is_rejecting")
fn is_rejecting(promise: Promise(a)) -> Promise(Bool)

pub fn from_js_fulfilled_test() {
  use result <- then(promise.from_js(js_resolve(42)))
  assert result == Ok(42)
}

pub fn from_js_rejected_test() {
  use result <- then(promise.from_js(js_reject("boom")))
  let assert Error(reason) = result
  assert js_error.message(reason) == "boom"
}

pub fn from_js_never_rejects_test() {
  use rejects <- then(is_rejecting(promise.from_js(js_reject("boom"))))
  assert !rejects
}

pub fn from_js_keeps_the_rejection_reason_test() {
  use result <- then(promise.from_js(js_reject("boom")))
  let assert Error(reason) = result
  assert decode.run(js_error.to_dynamic(reason), decode.string) == Ok("boom")
}
