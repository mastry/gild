// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! Type checking `async fn` and `await`.
//!
//! An async function's return annotation is the type of its body. Calling it
//! gives a `Promise` of that type, and `await` takes the value back out.

use crate::{assert_js_module_error, assert_js_module_infer};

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
  let x = await one()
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
  await sleep(10)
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
    True -> await one()
    False -> { await one() + 1 }
  }
  #(x, [await one()])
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
    _ -> await count_down(n - 1)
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
  async fn() { await one() + 1 }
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
  let x = await one()
  with_one(fn(y) { x + y })
}
",
        vec![("main", "fn() -> Promise(Int)")],
    );
}

#[test]
fn await_a_value_that_is_not_a_promise() {
    assert_js_module_error!("pub async fn main() { await 1 }");
}

#[test]
fn await_a_js_promise() {
    assert_js_module_error!(
        r#"
@external(javascript, "./ffi.mjs", "fetch")
fn fetch(url: String) -> JsPromise(String)

pub async fn main() {
  await fetch("https://example.com")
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
  await one() + x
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
  await one()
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
  [await one() + 1]
}
"
    );
}

#[test]
fn await_name_called_in_a_function_that_is_not_async() {
    assert_js_module_error!(
        "
async fn one() { 1 }

pub fn main() {
  await(one())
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
