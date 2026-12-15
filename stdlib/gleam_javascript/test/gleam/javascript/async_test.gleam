//// The library's `Promise` is the built-in type, so its functions and
//// `async`/`await` can be mixed freely.

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import gleam/javascript/promise.{type Promise}
import helper.{ObjectType}

async fn double(x: Int) -> Int {
  x * 2
}

pub async fn await_library_promise_test() -> Nil {
  let value = await promise.resolve(1)
  assert value == 1
}

pub fn library_function_on_async_result_test() -> Promise(Int) {
  double(2)
  |> promise.map(fn(x) { x + 1 })
  |> promise.tap(fn(x) {
    assert x == 5
  })
}

pub async fn await_nested_library_promise_test() -> Nil {
  // `promise.resolve` boxes the inner promise with the prelude's
  // `PromiseLayer`, which `await` unwraps, so one `await` gives the inner
  // promise and not its value.
  let inner = await promise.resolve(promise.resolve(1))
  let assert ObjectType = helper.type_of(inner)
  let value = await inner
  assert value == 1
}

async fn wrap_in_promise(x: Int) -> Promise(Int) {
  promise.resolve(x)
}

pub fn async_nested_result_through_library_test() -> Promise(Promise(Int)) {
  // An async function returning a promise boxes it; `promise.tap` sees the
  // inner promise, not its value.
  wrap_in_promise(1)
  |> promise.tap(fn(inner) {
    let assert ObjectType = helper.type_of(inner)
  })
}

pub async fn await_list_of_async_results_test() -> Nil {
  let values = await promise.await_list([double(1), double(2), double(3)])
  assert values == [2, 4, 6]
}

pub async fn await_promise_new_test() -> Nil {
  let value = await promise.new(fn(resolve) { resolve(42) })
  assert value == 42
}
