// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/js_error
import gild/promise
import gleam/dynamic/decode
import gleam/list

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

@external(javascript, "./promise_test_ffi.mjs", "js_throw_error")
fn js_throw_error(message: String) -> JsPromise(a)

@external(javascript, "./promise_test_ffi.mjs", "js_throw_value")
fn js_throw_value(value: String) -> JsPromise(a)

@external(javascript, "./promise_test_ffi.mjs", "count_call")
fn count_call() -> JsPromise(Int)

@external(javascript, "./promise_test_ffi.mjs", "call_count")
fn call_count() -> Int

@external(javascript, "./promise_test_ffi.mjs", "js_not_a_promise")
fn js_not_a_promise() -> JsPromise(Int)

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

pub async fn try_js_fulfilled_test() -> Nil {
  assert await promise.try_js(fn() { js_resolve(42) }) == Ok(42)
}

pub async fn try_js_rejected_test() -> Nil {
  let assert Error(reason) = await promise.try_js(fn() { js_reject("boom") })
  assert js_error.message(reason) == "boom"
}

pub async fn try_js_synchronous_throw_test() -> Nil {
  let assert Error(reason) =
    await promise.try_js(fn() { js_throw_error("boom") })
  assert js_error.message(reason) == "boom"
}

pub async fn try_js_keeps_a_thrown_non_error_test() -> Nil {
  let assert Error(reason) =
    await promise.try_js(fn() { js_throw_value("boom") })
  assert decode.run(js_error.to_dynamic(reason), decode.string) == Ok("boom")
}

pub async fn try_js_never_rejects_on_a_throw_test() -> Nil {
  assert !await is_rejecting(promise.try_js(fn() { js_throw_error("boom") }))
}

pub async fn try_js_panic_is_still_a_crash_test() -> Nil {
  let run: fn() -> JsPromise(Nil) = fn() { panic as "bug" }
  assert await is_rejecting(promise.try_js(run))
}

pub fn try_js_calls_the_thunk_right_away_test() {
  let before = call_count()
  let _ = promise.try_js(count_call)
  assert call_count() == before + 1
}

pub fn try_js_calls_the_thunk_right_away_after_many_calls_test() {
  let before = call_count()
  list.each(list.repeat(Nil, 600), fn(_) { promise.try_js(count_call) })
  assert call_count() == before + 600
}

pub async fn try_js_a_non_promise_is_an_error_test() -> Nil {
  let assert Error(reason) = await promise.try_js(js_not_a_promise)
  assert js_error.name(reason) == "TypeError"
}
