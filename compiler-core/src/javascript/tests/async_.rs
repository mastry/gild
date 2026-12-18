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

// The function that counts the call passes its arguments to the function
// with the body, so a parameter with the function's own name is fine.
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

// A value is boxed with `PromiseLayer` only when its type says it may be a
// promise.

#[test]
fn no_boxing_for_types_that_are_never_promises() {
    assert_js!(
        r#"
pub type User {
  User(name: String)
}

pub async fn int() -> Int { 1 }

pub async fn nil() -> Nil { Nil }

pub async fn result() -> Result(Int, String) { Ok(1) }

pub async fn list() -> List(Int) { [1] }

pub async fn tuple() -> #(Int, Int) { #(1, 2) }

pub async fn function() -> fn() -> Int { fn() { 1 } }

pub async fn record() -> User { User("a") }

pub async fn main() {
  let a = int().await
  nil().await
  let assert Ok(b) = result().await
  let c = list().await
  let d = tuple().await
  let e = function().await
  let f = record().await
  #(a, b, c, d, e, f)
}
"#
    );
}

#[test]
fn boxing_for_types_that_may_be_promises() {
    assert_js!(
        r#"
pub type Task

pub async fn promise(p: Promise(Int)) -> Promise(Int) { p }

pub async fn js_promise(p: JsPromise(Int)) -> JsPromise(Int) { p }

pub async fn generic(x: a) -> a { x }

pub async fn external(task: Task) -> Task { task }

pub async fn main(p: Promise(Int), j: JsPromise(Int), task: Task) {
  let a = promise(p).await
  let b = js_promise(j).await
  let c = generic(p).await
  let d = external(task).await
  #(a, b, c, d)
}
"#
    );
}

#[test]
fn no_boxing_for_a_custom_type_from_another_module() {
    assert_js!(
        (
            "thepackage",
            "other",
            "pub type User { User(name: String) }"
        ),
        r#"
import other.{type User}

pub async fn pass(user: User) -> User { user }

pub async fn main(user: User) { pass(user).await }
"#
    );
}

#[test]
fn boxing_for_an_external_type_from_another_module() {
    assert_js!(
        ("thepackage", "other", "pub type Task"),
        r#"
import other.{type Task}

pub async fn pass(task: Task) -> Task { task }

pub async fn main(task: Task) { pass(task).await }
"#
    );
}

#[test]
fn unboxed_await_is_bracketed_inside_an_expression() {
    assert_js!(
        r#"
pub type User {
  User(name: String)
}

async fn user() -> User { User("a") }

async fn pair() -> #(Int, Int) { #(1, 2) }

async fn adder() -> fn(Int) -> Int { fn(x) { x + 1 } }

pub async fn main() {
  let name = user().await.name
  let first = pair().await.0
  let two = adder().await(1)
  let sum = pair().await.1 + -pair().await.0
  #(name, first, two, sum)
}
"#
    );
}

#[test]
fn no_boxing_in_an_anonymous_async_function() {
    assert_js!(
        "
pub fn main() {
  let one = async fn() { 1 }
  let pass = async fn(x) { x }
  #(one, pass)
}
"
    );
}
