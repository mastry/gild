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
  // A tail `count_down(..).await` becomes a loop, so this doesn't overflow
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

/// A type from JavaScript whose values are promises.
type Task

@external(javascript, "./async_ffi.mjs", "makeTask")
fn make_task(value: Int) -> Task

@external(javascript, "./async_ffi.mjs", "taskValue")
fn task_value(task: Task) -> Promise(Int)

async fn give_task(value: Int) -> Task {
  make_task(value)
}

// Nothing in the type `Task` says its values are promises, so a returned
// `Task` is boxed like a `Promise`. Without the box the function's promise
// would resolve to the task's value instead of the task.
pub async fn external_type_holding_a_promise_is_not_flattened_test() {
  let task = give_task(5).await
  assert task_value(task).await == 5
}

pub type Point {
  Point(x: Int, y: Int)
}

async fn point() -> Point {
  Point(1, 2)
}

async fn offsets() -> #(Int, Int) {
  #(10, 20)
}

async fn scale() -> fn(Int) -> Int {
  fn(n) { n * 2 }
}

// Records, tuples and functions are returned without a box, and the
// `await` that reads one is used directly in a larger expression.
pub async fn await_of_an_unboxed_value_inside_an_expression_test() {
  assert point().await.x + point().await.y == 3
  assert offsets().await.1 - offsets().await.0 == 10
  assert scale().await(4) == 8
  assert -offsets().await.0 == -10
}

fn count_in_closure(n: Int) -> Promise(Int) {
  let count = async fn() {
    case n {
      0 -> 0
      _ -> 1 + count_in_closure(n - 1).await
    }
  }
  count()
}

// The only async function in this recursion is anonymous, so its calls have
// to be counted too.
pub async fn deep_recursion_through_only_an_anonymous_function_test() {
  assert count_in_closure(100_000).await == 100_000
}

async fn wide_closure_sum(n: Int) -> Int {
  let add = async fn(a, b, c, d, e, f, g, h) {
    case n {
      0 -> 0
      _ -> a + b + c + d + e + f + g + h + wide_closure_sum(n - 1).await
    }
  }
  add(n, 0, 0, 0, 0, 0, 0, 0).await
}

pub async fn deep_recursion_through_an_anonymous_function_with_arguments_test() {
  assert wide_closure_sum(10_000).await == 50_005_000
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

async fn wide(
  n: Int,
  a1: Int,
  a2: Int,
  a3: Int,
  a4: Int,
  a5: Int,
  a6: Int,
  a7: Int,
  a8: Int,
  a9: Int,
  a10: Int,
  a11: Int,
  a12: Int,
  a13: Int,
  a14: Int,
  a15: Int,
  a16: Int,
  a17: Int,
  a18: Int,
  a19: Int,
  a20: Int,
  a21: Int,
  a22: Int,
  a23: Int,
  a24: Int,
  a25: Int,
  a26: Int,
  a27: Int,
  a28: Int,
  a29: Int,
  a30: Int,
  a31: Int,
  a32: Int,
  a33: Int,
  a34: Int,
  a35: Int,
  a36: Int,
  a37: Int,
  a38: Int,
  a39: Int,
  a40: Int,
  a41: Int,
  a42: Int,
  a43: Int,
  a44: Int,
  a45: Int,
  a46: Int,
  a47: Int,
  a48: Int,
  a49: Int,
  a50: Int,
  a51: Int,
  a52: Int,
  a53: Int,
  a54: Int,
  a55: Int,
  a56: Int,
  a57: Int,
  a58: Int,
  a59: Int,
  a60: Int,
) -> Int {
  case n {
    0 -> 0
    _ ->
      n
      + wide(
        n - 1,
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        a10,
        a11,
        a12,
        a13,
        a14,
        a15,
        a16,
        a17,
        a18,
        a19,
        a20,
        a21,
        a22,
        a23,
        a24,
        a25,
        a26,
        a27,
        a28,
        a29,
        a30,
        a31,
        a32,
        a33,
        a34,
        a35,
        a36,
        a37,
        a38,
        a39,
        a40,
        a41,
        a42,
        a43,
        a44,
        a45,
        a46,
        a47,
        a48,
        a49,
        a50,
        a51,
        a52,
        a53,
        a54,
        a55,
        a56,
        a57,
        a58,
        a59,
        a60,
      ).await
  }
}

// A stack frame grows with the number of parameters, and a call that isn't
// yet suspended holds two frames, so the stack fills at a much lower depth
// than it does for a function with a few parameters.
pub async fn deep_recursion_with_many_parameters_test() {
  assert wide(
      2000,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
    ).await
    == 2_001_000
}

async fn record_then_wait(i: Int) -> Nil {
  case i {
    2000 -> record("last started")
    _ -> Nil
  }
  sleep(1).await
}

fn start_all(i: Int, last: Promise(Nil)) -> Promise(Nil) {
  case i > 2000 {
    True -> last
    False -> start_all(i + 1, record_then_wait(i))
  }
}

// The depth check counts calls that are nested, not calls made one after
// another, so each of these runs up to its first `await` before the next
// one is made, however many there are.
pub async fn many_calls_in_a_row_each_start_when_called_test() {
  let last = start_all(1, identity(Nil))
  record("all called")
  last.await
  assert take_log() == "last started,all called"
}

async fn crash() -> Int {
  sleep(1).await
  panic as "crash"
}

pub async fn crash_rejects_the_promise_test() {
  assert is_rejected(crash()).await
  assert !is_rejected(delayed(1)).await
}

pub async fn plain_closure_inside_async_function_test() {
  let x = delayed(1).await
  let add = fn(y) { x + y }
  assert add(2) == 3
}
