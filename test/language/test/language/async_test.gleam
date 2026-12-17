// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Runtime behaviour of `async fn` and `await`. gleeunit awaits test
//! functions that return a promise.

@external(javascript, "./async_ffi.mjs", "sleep")
fn sleep(ms: Int) -> Promise(Nil)

@external(javascript, "./async_ffi.mjs", "isRejected")
fn is_rejected(promise: Promise(a)) -> Promise(Bool)

@external(javascript, "./async_ffi.mjs", "record")
fn record(entry: String) -> Nil

@external(javascript, "./async_ffi.mjs", "takeLog")
fn take_log() -> String

async fn delayed(value: a) -> a {
  sleep(1).await
  value
}

async fn identity(value: a) -> a {
  value
}

fn side(entry: String, value: a) -> a {
  record(entry)
  value
}

pub async fn await_a_value_test() {
  assert delayed(1).await == 1
}

pub async fn nested_promises_are_not_flattened_test() {
  let outer: Promise(Promise(Int)) = identity(delayed(2))
  let inner = outer.await
  assert inner.await == 2
}

pub async fn async_anonymous_function_test() {
  let add = async fn(x) { delayed(x).await + 1 }
  assert add(1).await == 2
}

pub async fn evaluation_order_with_await_in_arguments_test() {
  let _ = take_log()
  let result = #(side("a", 1), delayed(side("b", 2)).await, side("c", 3))
  assert result == #(1, 2, 3)
  assert take_log() == "a,b,c"
}

pub async fn evaluation_order_with_await_in_a_block_test() {
  let _ = take_log()
  let result = #(
    side("a", 1),
    {
      let x = delayed(2).await
      side("b", x)
    },
    side("c", 3),
  )
  assert result == #(1, 2, 3)
  assert take_log() == "a,b,c"
}

pub async fn await_in_case_test() {
  let result = case delayed(1).await {
    1 -> delayed("one").await
    _ -> "other"
  }
  assert result == "one"
}

async fn count_down(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> count_down(n - 1).await
  }
}

pub async fn deep_tail_await_recursion_test() {
  // A tail `await count_down(..)` becomes a loop, so this doesn't overflow
  // the stack.
  assert count_down(100_000).await == 0
}

async fn sum_down(n: Int, total: Int) -> Int {
  case n {
    0 -> total
    _ -> {
      sleep(0).await
      sum_down(n - 1, total + n).await
    }
  }
}

pub async fn tail_await_recursion_with_awaits_in_the_body_test() {
  assert sum_down(100, 0).await == 5050
}

async fn last_reader(n: Int, read: fn() -> Int) -> Int {
  case n {
    0 -> read()
    _ -> last_reader(n - 1, fn() { n }).await
  }
}

pub async fn tail_await_recursion_with_a_captured_parameter_test() {
  assert last_reader(3, fn() { 0 }).await == 1
}

async fn non_tail_sum(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> n + non_tail_sum(n - 1).await
  }
}

pub async fn non_tail_await_recursion_test() {
  assert non_tail_sum(1000).await == 500_500
}

// Each call runs synchronously until its first `await` suspends, so without
// the depth check in every async function these nest on one stack and
// overflow it.
pub async fn deep_non_tail_await_recursion_test() {
  assert non_tail_sum(100_000).await == 5_000_050_000
}

async fn apply(f: fn(Int) -> Promise(Int), n: Int) -> Int {
  f(n).await
}

async fn count_through_closure(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> 1 + apply(async fn(m) { count_through_closure(m).await }, n - 1).await
  }
}

pub async fn deep_recursion_through_an_anonymous_function_test() {
  assert count_through_closure(100_000).await == 100_000
}

async fn shadowed(shadowed: Int) -> Int {
  case shadowed {
    0 -> 0
    _ -> 1 + shadowed_again(shadowed - 1).await
  }
}

async fn shadowed_again(n: Int) -> Int {
  shadowed(n).await
}

pub async fn deep_recursion_with_a_parameter_named_like_its_function_test() {
  assert shadowed(100_000).await == 100_000
}

async fn crash() -> Int {
  sleep(1).await
  panic as "crash"
}

pub async fn crash_rejects_the_promise_test() {
  assert is_rejected(crash()).await
  assert !{ await is_rejected(delayed(1)) }
}

pub async fn plain_closure_inside_async_function_test() {
  let x = delayed(1).await
  let add = fn(y) { x + y }
  assert add(2) == 3
}
