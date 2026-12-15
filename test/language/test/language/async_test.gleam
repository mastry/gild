// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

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
  await sleep(1)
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
  assert await delayed(1) == 1
}

pub async fn nested_promises_are_not_flattened_test() {
  let outer: Promise(Promise(Int)) = identity(delayed(2))
  let inner = await outer
  assert await inner == 2
}

pub async fn async_anonymous_function_test() {
  let add = async fn(x) { await delayed(x) + 1 }
  assert await add(1) == 2
}

pub async fn evaluation_order_with_await_in_arguments_test() {
  let _ = take_log()
  let result = #(side("a", 1), await delayed(side("b", 2)), side("c", 3))
  assert result == #(1, 2, 3)
  assert take_log() == "a,b,c"
}

pub async fn evaluation_order_with_await_in_a_block_test() {
  let _ = take_log()
  let result = #(
    side("a", 1),
    {
      let x = await delayed(2)
      side("b", x)
    },
    side("c", 3),
  )
  assert result == #(1, 2, 3)
  assert take_log() == "a,b,c"
}

pub async fn await_in_case_test() {
  let result = case await delayed(1) {
    1 -> await delayed("one")
    _ -> "other"
  }
  assert result == "one"
}

async fn count_down(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> await count_down(n - 1)
  }
}

pub async fn deep_tail_await_recursion_test() {
  // A tail `await count_down(..)` becomes a loop, so this doesn't overflow
  // the stack.
  assert await count_down(100_000) == 0
}

async fn sum_down(n: Int, total: Int) -> Int {
  case n {
    0 -> total
    _ -> {
      await sleep(0)
      await sum_down(n - 1, total + n)
    }
  }
}

pub async fn tail_await_recursion_with_awaits_in_the_body_test() {
  assert await sum_down(100, 0) == 5050
}

async fn last_reader(n: Int, read: fn() -> Int) -> Int {
  case n {
    0 -> read()
    _ -> await last_reader(n - 1, fn() { n })
  }
}

pub async fn tail_await_recursion_with_a_captured_parameter_test() {
  assert await last_reader(3, fn() { 0 }) == 1
}

async fn non_tail_sum(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> n + await non_tail_sum(n - 1)
  }
}

pub async fn non_tail_await_recursion_test() {
  assert await non_tail_sum(1000) == 500_500
}

// Each call runs synchronously until its first `await` suspends, so without
// the depth check in every async function these nest on one stack and
// overflow it.
pub async fn deep_non_tail_await_recursion_test() {
  assert await non_tail_sum(100_000) == 5_000_050_000
}

async fn apply(f: fn(Int) -> Promise(Int), n: Int) -> Int {
  await f(n)
}

async fn count_through_closure(n: Int) -> Int {
  case n {
    0 -> 0
    _ -> 1 + await apply(async fn(m) { await count_through_closure(m) }, n - 1)
  }
}

pub async fn deep_recursion_through_an_anonymous_function_test() {
  assert await count_through_closure(100_000) == 100_000
}

async fn shadowed(shadowed: Int) -> Int {
  case shadowed {
    0 -> 0
    _ -> 1 + await shadowed_again(shadowed - 1)
  }
}

async fn shadowed_again(n: Int) -> Int {
  await shadowed(n)
}

pub async fn deep_recursion_with_a_parameter_named_like_its_function_test() {
  assert await shadowed(100_000) == 100_000
}

async fn crash() -> Int {
  await sleep(1)
  panic as "crash"
}

pub async fn crash_rejects_the_promise_test() {
  assert await is_rejected(crash())
  assert !{ await is_rejected(delayed(1)) }
}

pub async fn plain_closure_inside_async_function_test() {
  let x = await delayed(1)
  let add = fn(y) { x + y }
  assert add(2) == 3
}
