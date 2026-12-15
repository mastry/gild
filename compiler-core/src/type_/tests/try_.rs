// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! Type checking `?`. `value?` needs `value: Result(a, e)` and has type `a`.
//! The enclosing function's body must be a `Result(b, e)` with the same
//! error type.

use crate::{assert_js_module_error, assert_js_module_infer};

#[test]
fn try_gives_the_ok_value() {
    assert_js_module_infer!(
        "
fn parse(s: String) -> Result(Int, String) { Ok(1) }

pub fn main(s) {
  let n = parse(s)?
  Ok(n + 1)
}
",
        vec![("main", "fn(String) -> Result(Int, String)")],
    );
}

#[test]
fn try_with_an_annotated_return_type() {
    assert_js_module_infer!(
        "
fn parse(s: String) -> Result(Int, String) { Ok(1) }

pub fn main(s) -> Result(Bool, String) {
  Ok(parse(s)? > 1)
}
",
        vec![("main", "fn(String) -> Result(Bool, String)")],
    );
}

#[test]
fn try_sets_the_error_type_of_an_unannotated_function() {
    assert_js_module_infer!(
        "
pub fn main(r: Result(Int, Nil)) {
  Ok(r? + 1)
}
",
        vec![("main", "fn(Result(Int, Nil)) -> Result(Int, Nil)")],
    );
}

#[test]
fn generic_try() {
    assert_js_module_infer!(
        "pub fn first(r) { Ok(r?) }",
        vec![("first", "fn(Result(a, b)) -> Result(a, b)")],
    );
}

#[test]
fn try_in_a_call_chain() {
    assert_js_module_infer!(
        "
pub type User { User(name: String) }

fn get(id: Int) -> Result(User, Nil) { Ok(User(\"x\")) }

pub fn name(id) {
  Ok(get(id)?.name)
}
",
        vec![
            ("User", "fn(String) -> User"),
            ("name", "fn(Int) -> Result(String, Nil)")
        ],
    );
}

#[test]
fn try_after_a_pipe_step() {
    assert_js_module_infer!(
        "
fn parse(s: String) -> Result(Int, Nil) { Ok(1) }

fn double(n: Int) -> Int { n * 2 }

pub fn main(s) {
  Ok(s |> parse? |> double)
}
",
        vec![("main", "fn(String) -> Result(Int, Nil)")],
    );
}

#[test]
fn try_in_an_anonymous_function_returns_from_it() {
    assert_js_module_infer!(
        "
pub fn make() {
  fn(r: Result(Int, Nil)) { Ok(r? + 1) }
}
",
        vec![("make", "fn() -> fn(Result(Int, Nil)) -> Result(Int, Nil)")],
    );
}

#[test]
fn try_in_a_use_callback_returns_from_it() {
    assert_js_module_infer!(
        "
fn with(f: fn(Int) -> a) -> a { f(1) }

pub fn main(r: Result(Int, Nil)) -> Int {
  use x <- with
  let _ = fn() { Ok(r? + x) }
  x
}
",
        vec![("main", "fn(Result(Int, Nil)) -> Int")],
    );
}

#[test]
fn try_with_await() {
    assert_js_module_infer!(
        "
async fn fetch(id: Int) -> Result(String, Nil) { Ok(\"x\") }

pub async fn main(id) {
  let body = await fetch(id)?
  Ok(body)
}
",
        vec![("main", "fn(Int) -> Promise(Result(String, Nil))")],
    );
}

#[test]
fn try_in_an_async_function_with_annotation() {
    assert_js_module_infer!(
        "
async fn fetch(id: Int) -> Result(String, Nil) { Ok(\"x\") }

pub async fn main(id) -> Result(Int, Nil) {
  let _ = await fetch(id)?
  Ok(1)
}
",
        vec![("main", "fn(Int) -> Promise(Result(Int, Nil))")],
    );
}

#[test]
fn try_on_a_value_that_is_not_a_result() {
    assert_js_module_error!("pub fn main() { Ok(1?) }");
}

#[test]
fn try_in_a_function_that_does_not_return_a_result() {
    assert_js_module_error!(
        "
pub fn main(r: Result(Int, Nil)) -> Int {
  r?
}
"
    );
}

#[test]
fn try_with_a_different_error_type() {
    assert_js_module_error!(
        "
pub fn main(a: Result(Int, Nil), b: Result(Int, String)) {
  let x = a?
  let y = b?
  Ok(x + y)
}
"
    );
}

#[test]
fn try_in_an_unannotated_function_whose_body_is_not_a_result() {
    assert_js_module_error!(
        "
pub fn main(r: Result(Int, Nil)) {
  let x = r?
  x + 1
}
"
    );
}

#[test]
fn await_without_try_in_a_promise_of_result() {
    assert_js_module_error!(
        "
async fn fetch() -> Result(String, Nil) { Ok(\"x\") }

pub async fn main() {
  let body: String = await fetch()
  Ok(body)
}
"
    );
}

#[test]
fn try_in_an_unannotated_function_whose_body_has_another_error_type() {
    assert_js_module_error!(
        "
pub fn main(r: Result(Int, Nil)) {
  let x = r?
  Error(\"x\")
}
"
    );
}
