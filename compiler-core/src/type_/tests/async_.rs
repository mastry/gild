// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Type checking `async fn` and `await`.
//!
//! An async function's return annotation is the type of its body. Calling it
//! gives a `Promise` of that type, and `await` takes the value back out.

use crate::{
    assert_js_module_error, assert_js_module_infer, assert_module_infer, assert_no_warnings,
    assert_warning,
};

#[test]
fn async_function_returns_a_promise_of_its_body() {
    assert_js_module_infer!(
        "pub async fn main() { 1 }",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn return_annotation_is_the_body_type() {
    assert_js_module_infer!(
        "pub async fn main() -> Int { 1 }",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn generic_async_function() {
    assert_js_module_infer!(
        "pub async fn identity(x) { x }",
        vec![("identity", "fn(a) -> Promise(a)")],
    );
}

#[test]
fn await_gives_the_promise_value() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

pub async fn two() {
  let x = one().await
  x + 1
}
",
        vec![("two", "fn() -> Promise(Int)")],
    );
}

#[test]
fn await_an_external_promise() {
    assert_js_module_infer!(
        r#"
@external(javascript, "./ffi.mjs", "sleep")
fn sleep(ms: Int) -> Promise(Nil)

pub async fn main() {
  sleep(10).await
}
"#,
        vec![("main", "fn() -> Promise(Nil)")],
    );
}

#[test]
fn await_in_nested_expressions() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

pub async fn main(flag) {
  let x = case flag {
    True -> one().await
    False -> { one().await + 1 }
  }
  #(x, [one().await])
}
",
        vec![("main", "fn(Bool) -> Promise(#(Int, List(Int)))")],
    );
}

#[test]
fn recursive_async_function() {
    assert_js_module_infer!(
        "
pub async fn count_down(n) {
  case n {
    0 -> 0
    _ -> count_down(n - 1).await
  }
}
",
        vec![("count_down", "fn(Int) -> Promise(Int)")],
    );
}

#[test]
fn async_anonymous_function() {
    assert_js_module_infer!(
        "pub fn make() { async fn(x) { x + 1 } }",
        vec![("make", "fn() -> fn(Int) -> Promise(Int)")],
    );
}

#[test]
fn async_anonymous_function_with_return_annotation() {
    assert_js_module_infer!(
        "pub fn make() { async fn(x: Int) -> Int { x } }",
        vec![("make", "fn() -> fn(Int) -> Promise(Int)")],
    );
}

#[test]
fn async_function_passed_as_argument() {
    assert_js_module_infer!(
        "
fn apply(f: fn(Int) -> Promise(Int)) -> Promise(Int) { f(1) }

pub fn main() {
  apply(async fn(x) { x })
}
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn async_module_function_passed_as_argument() {
    assert_js_module_infer!(
        "
fn apply(f: fn(Int) -> b) -> b { f(1) }

async fn double(x) { x * 2 }

pub fn main() {
  apply(double)
}
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn async_anonymous_function_awaits() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

pub fn make() {
  async fn() { one().await + 1 }
}
",
        vec![("make", "fn() -> fn() -> Promise(Int)")],
    );
}

#[test]
fn use_callback_can_be_async() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

fn with_one(f: fn(Int) -> a) -> a { f(1) }

pub async fn main() {
  let x = one().await
  with_one(fn(y) { x + y })
}
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn await_a_value_that_is_not_a_promise() {
    assert_js_module_error!("pub async fn main(x: Int) { x.await }");
}

#[test]
fn await_a_js_promise() {
    assert_js_module_error!(
        r#"
@external(javascript, "./ffi.mjs", "fetch")
fn fetch(url: String) -> JsPromise(String)

pub async fn main() {
  fetch("https://example.com").await
}
"#
    );
}

#[test]
fn await_in_a_use_callback() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn each(f: fn(Int) -> a) -> a { f(1) }

pub async fn main() {
  use x <- each
  one().await + x
}
"
    );
}

#[test]
fn promise_return_annotation_on_async_function() {
    assert_js_module_error!("pub async fn main() -> Promise(Int) { 1 }");
}

#[test]
fn async_result_used_without_await() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub fn main() {
  one() + 1
}
"
    );
}

#[test]
fn async_external_function() {
    assert_js_module_error!(
        r#"
@external(javascript, "./ffi.mjs", "run")
pub async fn run() -> Int
"#
    );
}

#[test]
fn await_in_a_function_that_is_not_async() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub fn main() {
  one().await
}
"
    );
}

#[test]
fn await_in_nested_expression_in_a_function_that_is_not_async() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub fn main() {
  [one().await + 1]
}
"
    );
}

#[test]
fn await_as_an_ordinary_name_outside_async_functions() {
    assert_js_module_infer!(
        "
fn await(x) { x }

pub fn main() {
  let x = await(1)
  let y = await
  #(x, y(2))
}
",
        vec![("main", "fn() -> #(Int, Int)")],
    );
}

#[test]
fn postfix_await_gives_the_promise_value() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

pub async fn main() { one().await + 1 }
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn postfix_await_then_try() {
    assert_js_module_infer!(
        "
async fn get() { Ok(1) }

pub async fn main() {
  let x = get().await?
  Ok(x)
}
",
        vec![("main", "fn() -> Promise(Result(Int, a))")],
    );
}

#[test]
fn postfix_await_twice() {
    assert_js_module_infer!(
        "pub async fn main(p: Promise(Promise(Int))) { p.await.await }",
        vec![("main", "fn(Promise(Promise(Int))) -> Promise(Int)")],
    );
}

#[test]
fn postfix_await_unknown_type() {
    assert_js_module_infer!(
        "pub fn main() { async fn(p) { p.await } }",
        vec![("main", "fn() -> fn(Promise(a)) -> Promise(a)")],
    );
}

#[test]
fn module_await_wins_over_a_shadowing_variable() {
    // As in Gleam, a variable named like a module still allows a module
    // select when the variable has no such field.
    assert_module_infer!(
        ("promise", "pub fn await(p, f) { f(p) }"),
        "
import promise

pub fn main(promise: Promise(Int)) { promise.await(promise, fn(x) { x }) }
",
        vec![("main", "fn(Promise(Int)) -> Promise(Int)")],
    );
}

#[test]
fn module_await_wins_in_use_with_a_shadowing_variable() {
    assert_module_infer!(
        ("promise", "pub fn await(p, f) { f(p) }"),
        "
import promise

pub fn main(promise: Int) {
  use x <- promise.await(promise)
  x + 1
}
",
        vec![("main", "fn(Int) -> Int")],
    );
}

#[test]
fn postfix_await_on_variable_named_like_a_module_without_await() {
    assert_module_infer!(
        ("promise", "pub fn resolve(x) { x }"),
        "
import promise

pub async fn main(promise: Promise(Int)) { promise.await }
",
        vec![("main", "fn(Promise(Int)) -> Promise(Int)")],
    );
}

#[test]
fn pipe_into_module_await_with_a_shadowing_variable() {
    assert_module_infer!(
        ("m", "pub fn await(x: Int) { x }"),
        "
import m

pub fn main(m: Int) { m |> m.await }
",
        vec![("main", "fn(Int) -> Int")],
    );
}

#[test]
fn module_function_named_await_is_a_module_select() {
    assert_module_infer!(
        ("promise", "pub fn await(p, f) { f(p) }"),
        "
import promise

pub fn main() { promise.await(1, fn(x) { x }) }
",
        vec![("main", "fn() -> Int")],
    );
}

#[test]
fn record_field_named_await() {
    assert_js_module_infer!(
        "
pub type R { R(await: Int) }

pub fn main(r: R) { r.await }
",
        vec![("R", "fn(Int) -> R"), ("main", "fn(R) -> Int")],
    );
}

#[test]
fn case_postfix_await() {
    assert_js_module_infer!(
        "pub async fn main(p: Promise(Int)) { case p { x -> x }.await }",
        vec![("main", "fn(Promise(Int)) -> Promise(Int)")],
    );
}

#[test]
fn pipe_postfix_await() {
    assert_js_module_infer!(
        "
async fn f(x: Int) { x + 1 }

pub async fn main() { 1 |> f.await }
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn pipe_postfix_await_try() {
    assert_js_module_infer!(
        "
async fn f(x: Int) { Ok(x) }

pub async fn main() {
  let y = 1 |> f.await?
  Ok(y)
}
",
        vec![("main", "fn() -> Promise(Result(Int, a))")],
    );
}

#[test]
fn pipe_into_module_function_named_await() {
    assert_module_infer!(
        ("m", "pub fn await(x: Int) { x }"),
        "
import m

pub fn main() { 1 |> m.await }
",
        vec![("main", "fn() -> Int")],
    );
}

#[test]
fn pipe_into_record_field_named_await() {
    assert_js_module_infer!(
        "
pub type C { C(await: fn(Int) -> Int) }

pub fn main(c: C) { 1 |> c.await }
",
        vec![("C", "fn(fn(Int) -> Int) -> C"), ("main", "fn(C) -> Int")],
    );
}

#[test]
fn postfix_await_on_unknown_variable_reports_only_that() {
    assert_js_module_error!("pub fn main() { nope().await }");
}

#[test]
fn postfix_await_on_record_with_await_in_some_variants() {
    assert_js_module_error!(
        "
pub type T {
  A(await: Int)
  B(x: Int)
}

pub fn main(t: T) { t.await }
"
    );
}

// A promise used as a statement: nothing waits for it.

#[test]
fn unused_promise_in_async_function() {
    assert_warning!(
        "
pub async fn save() { Nil }

pub async fn main() {
  save()
  Nil
}
"
    );
}

#[test]
fn unused_promise_in_plain_function() {
    assert_warning!(
        "
pub async fn save() { Nil }

pub fn main() {
  save()
  Nil
}
"
    );
}

#[test]
fn unused_promise_of_a_result() {
    assert_warning!(
        "
pub async fn save() { Ok(Nil) }

pub async fn main() {
  save()
  Nil
}
"
    );
}

#[test]
fn unused_js_promise() {
    assert_warning!(
        r#"
@external(javascript, "./ffi.mjs", "save")
pub fn save() -> JsPromise(Nil)

pub async fn main() {
  save()
  Nil
}
"#
    );
}

#[test]
fn unused_promise_from_a_block_cannot_take_await() {
    assert_warning!(
        "
pub async fn save() { Nil }

pub async fn main() {
  { save() }
  Nil
}
"
    );
}

#[test]
fn unused_promise_in_use_callback_cannot_take_await() {
    assert_warning!(
        "
pub async fn save() { Nil }

fn run(f: fn() -> a) -> a { f() }

pub async fn main() {
  use <- run
  save()
  Nil
}
"
    );
}

#[test]
fn unused_promise_variable() {
    assert_warning!(
        "
pub async fn main(promise: Promise(Int)) {
  promise
  Nil
}
"
    );
}

#[test]
fn promise_assigned_to_discard_is_not_unused() {
    assert_no_warnings!(
        "
pub async fn save() { Nil }

pub async fn main() {
  let _ = save()
  Nil
}
"
    );
}

#[test]
fn awaited_promise_is_not_unused() {
    assert_no_warnings!(
        "
pub async fn save() { Nil }

pub async fn main() {
  save().await
  Nil
}
"
    );
}

#[test]
fn returned_promise_is_not_unused() {
    assert_no_warnings!(
        "
pub async fn save() { Nil }

pub fn main() {
  save()
}
"
    );
}

// A promise where its value was expected: the `.await` was forgotten.

#[test]
fn forgotten_await_in_operator() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub async fn main() { one() + 1 }
"
    );
}

#[test]
fn forgotten_await_in_argument() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn double(x: Int) { x * 2 }

pub async fn main() { double(one()) }
"
    );
}

#[test]
fn forgotten_await_in_pipeline() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn double(x: Int) { x * 2 }

pub async fn main() { one() |> double }
"
    );
}

#[test]
fn forgotten_await_in_annotated_assignment() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub async fn main() {
  let x: Int = one()
  x
}
"
    );
}

#[test]
fn no_await_hint_when_the_promise_has_another_value_type() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub async fn main() {
  let x: String = one()
  x
}
"
    );
}

// `.await` in a function that isn't async: the message says which kind of
// function it is in.

#[test]
fn await_in_plain_anonymous_function_inside_async_function() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn apply(f: fn() -> a) -> a { f() }

pub async fn main() {
  apply(fn() { one().await })
}
"
    );
}

#[test]
fn await_in_plain_anonymous_function_inside_plain_function() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn apply(f: fn() -> a) -> a { f() }

pub fn main() {
  apply(fn() { one().await })
}
"
    );
}

#[test]
fn await_in_use_callback_inside_plain_function() {
    assert_js_module_error!(
        "
async fn one() { 1 }

fn apply(f: fn() -> a) -> a { f() }

pub fn main() {
  use <- apply
  one().await
}
"
    );
}

// A pattern that can't match because the value is a promise.

#[test]
fn case_on_a_promise() {
    assert_js_module_error!(
        "
async fn load() { Ok(1) }

pub async fn main() {
  case load() {
    Ok(n) -> n
    Error(Nil) -> 0
  }
}
"
    );
}

#[test]
fn let_assert_on_a_promise() {
    assert_js_module_error!(
        "
async fn load() { Ok(1) }

pub async fn main() {
  let assert Ok(n) = load()
  n
}
"
    );
}

#[test]
fn no_await_hint_for_a_promise_nested_in_the_matched_value() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub async fn main() {
  case #(1, one()) {
    #(_, 2) -> 2
    _ -> 0
  }
}
"
    );
}

#[test]
fn variable_pattern_on_a_promise_is_fine() {
    assert_js_module_infer!(
        "
async fn one() { 1 }

pub async fn main() {
  case one() {
    promise -> promise.await
  }
}
",
        vec![("main", "fn() -> Promise(Int)")]
    );
}

// `.await` can follow the last step of a pipeline when the step is a
// function, so the hint offers it there.

#[test]
fn unused_promise_from_a_pipeline_into_a_function() {
    assert_warning!(
        "
pub async fn save(x: Int) { x }

pub async fn main() {
  1 |> save
  Nil
}
"
    );
}

#[test]
fn unused_promise_from_a_pipeline_into_a_call_cannot_take_await() {
    assert_warning!(
        "
pub async fn save(x: Int, y: Int) { x + y }

pub async fn main() {
  1 |> save(2)
  Nil
}
"
    );
}
