// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! JavaScript generated for `async fn` and `await`.
//!
//! Returns from an async function box promises with `PromiseLayer.wrap`, and
//! `await` unboxes them with `PromiseLayer.unwrap`, so a `Promise(Promise(a))`
//! isn't flattened by JavaScript.

use crate::{assert_js, assert_ts_def};

#[test]
fn async_module_functions() {
    assert_js!(
        "
async fn one() { 1 }

pub async fn two() {
  let x = one().await
  x + 1
}
"
    );
}

#[test]
fn async_anonymous_function() {
    assert_js!(
        "
async fn one() { 1 }

pub fn make() {
  async fn(x) { one().await + x }
}
"
    );
}

#[test]
fn await_in_call_arguments() {
    assert_js!(
        "
async fn one() { 1 }

fn add(a, b, c) { a + b + c }

pub async fn main() {
  add(1, one().await, 3)
}
"
    );
}

#[test]
fn await_in_a_block_in_a_strict_position_uses_an_async_iife() {
    assert_js!(
        "
async fn one() { 1 }

fn side(x) { x }

pub async fn main() {
  #(side(1), { let y = one().await y + 1 }, side(3))
}
"
    );
}

#[test]
fn iife_without_await_in_an_async_function_stays_synchronous() {
    assert_js!(
        "
fn side(x) { x }

pub async fn main() {
  #(side(1), { let y = 2 y + 1 }, side(3))
}
"
    );
}

#[test]
fn plain_function_inside_an_async_function_returns_unboxed_values() {
    assert_js!(
        "
async fn one() { 1 }

pub async fn main() {
  let x = one().await
  fn(y) { x + y }
}
"
    );
}

#[test]
fn let_in_tail_position() {
    assert_js!(
        "
async fn one() { 1 }

pub async fn main() {
  let x = one().await
}
"
    );
}

#[test]
fn await_as_case_subject_and_in_clauses() {
    assert_js!(
        "
async fn one() { 1 }

pub async fn main() {
  case one().await {
    1 -> one().await
    _ -> 0
  }
}
"
    );
}

#[test]
fn await_in_a_pipeline() {
    assert_js!(
        "
async fn one() { 1 }

fn double(x) { x * 2 }

pub async fn main() {
  one().await |> double
}
"
    );
}

#[test]
fn use_callback_in_an_async_function() {
    assert_js!(
        "
async fn one() { 1 }

fn with(f: fn(Int) -> a) -> a { f(1) }

pub async fn main() {
  let x = one().await
  use y <- with
  x + y
}
"
    );
}

#[test]
fn async_function_typescript() {
    assert_ts_def!(
        "
pub async fn one() -> Int { 1 }

pub fn make() { async fn(x: Int) { x } }
"
    );
}

#[test]
fn tail_await_of_self_becomes_a_loop() {
    assert_js!(
        "
async fn tick() { Nil }

pub async fn count_down(n, total) {
  case n {
    0 -> total
    _ -> {
      tick().await
      count_down(n - 1, total + n).await
    }
  }
}
"
    );
}

#[test]
fn tail_await_of_self_with_a_captured_parameter() {
    assert_js!(
        "
pub async fn loop(n, read) {
  case n {
    0 -> read()
    _ -> loop(n - 1, fn() { n }).await
  }
}
"
    );
}

#[test]
fn non_tail_await_of_self_is_not_a_loop() {
    assert_js!(
        "
pub async fn sum(n) {
  case n {
    0 -> 0
    _ -> n + sum(n - 1).await
  }
}
"
    );
}

#[test]
fn tail_await_of_another_function_is_not_a_loop() {
    assert_js!(
        "
async fn other(n) { n }

pub async fn main(n) {
  other(n).await
}
"
    );
}

#[test]
fn tail_await_of_self_inside_an_anonymous_function_is_not_a_loop() {
    assert_js!(
        "
pub async fn main(n) {
  case n {
    0 -> 0
    _ -> {
      let f = async fn() { main(n - 1).await }
      f().await
    }
  }
}
"
    );
}

// Deep async recursion moves onto a fresh stack by calling the function
// again; a parameter with the function's name would shadow it, so the
// function awaits the fresh stack instead.
#[test]
fn async_depth_check_with_a_parameter_named_like_the_function() {
    assert_js!(
        "
pub async fn count(count) {
  case count {
    0 -> 0
    _ -> 1 + count_again(count - 1).await
  }
}

async fn count_again(n) {
  count(n).await
}
"
    );
}

#[test]
fn async_depth_check_passes_discarded_arguments_on() {
    assert_js!(
        "
pub async fn count(_, _, n) {
  case n {
    0 -> 0
    _ -> 1 + count(1, 2, n - 1).await
  }
}
"
    );
}

#[test]
fn postfix_await() {
    assert_js!(
        "
async fn one() { 1 }

pub async fn two() {
  let x = one().await
  x + 1
}
"
    );
}

#[test]
fn postfix_await_then_try() {
    assert_js!(
        "
async fn get() { Ok(1) }

pub async fn main() {
  let x = get().await?
  Ok(x + 1)
}
"
    );
}

#[test]
fn pipe_postfix_await() {
    assert_js!(
        "
async fn f(x: Int) { x + 1 }

pub async fn main() { 1 |> f.await }
"
    );
}
