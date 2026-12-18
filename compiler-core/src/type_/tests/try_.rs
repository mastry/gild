// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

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
  let body = fetch(id).await?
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
  let _ = fetch(id).await?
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
  let body: String = fetch().await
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

// `@from`: when the function's error type has a `@from` variant for the
// value's error type, `?` wraps the error in it.

#[test]
fn try_converts_the_error_with_a_from_variant() {
    assert_js_module_infer!(
        "
pub type ParseError { ParseError }

pub type AppError {
  @from
  Parse(ParseError)
  Other
}

fn parse(s: String) -> Result(Int, ParseError) { Ok(1) }

pub fn main(s) -> Result(Int, AppError) {
  Ok(parse(s)? + 1)
}
",
        vec![
            ("Other", "AppError"),
            ("Parse", "fn(ParseError) -> AppError"),
            ("ParseError", "ParseError"),
            ("main", "fn(String) -> Result(Int, AppError)"),
        ],
    );
}

#[test]
fn try_converts_errors_of_several_types() {
    assert_js_module_infer!(
        "
pub type AppError {
  @from
  Missing(Nil)
  @from
  Message(reason: String)
}

pub fn main(a: Result(Int, Nil), b: Result(Int, String)) -> Result(Int, AppError) {
  Ok(a? + b?)
}
",
        vec![
            ("Message", "fn(String) -> AppError"),
            ("Missing", "fn(Nil) -> AppError"),
            (
                "main",
                "fn(Result(Int, Nil), Result(Int, String)) -> Result(Int, AppError)"
            ),
        ],
    );
}

#[test]
fn try_converts_to_a_generic_error_type() {
    assert_js_module_infer!(
        "
pub type Inner(a) { Inner(a) }

pub type Outer(a) {
  @from
  Wrapped(Inner(a))
}

pub fn main(r: Result(Int, Inner(String))) -> Result(Int, Outer(String)) {
  Ok(r? + 1)
}
",
        vec![
            ("Inner", "fn(a) -> Inner(a)"),
            ("Wrapped", "fn(Inner(a)) -> Outer(a)"),
            (
                "main",
                "fn(Result(Int, Inner(String))) -> Result(Int, Outer(String))"
            ),
        ],
    );
}

#[test]
fn try_with_the_function_error_type_is_not_converted() {
    assert_js_module_infer!(
        "
pub type AppError {
  @from
  Missing(Nil)
}

pub fn main(a: Result(Int, AppError), b: Result(Int, Nil)) -> Result(Int, AppError) {
  Ok(a? + b?)
}
",
        vec![
            ("Missing", "fn(Nil) -> AppError"),
            (
                "main",
                "fn(Result(Int, AppError), Result(Int, Nil)) -> Result(Int, AppError)"
            ),
        ],
    );
}

#[test]
fn from_variant_makes_a_private_variant_used() {
    crate::assert_js_no_warnings!(
        "
type AppError {
  @from
  Missing(Nil)
}

fn get(r: Result(Int, Nil)) -> Result(Int, AppError) {
  Ok(r? + 1)
}

pub fn main(r) -> Bool {
  get(r) == get(r)
}
"
    );
}

#[test]
fn try_does_not_convert_with_a_variant_without_from() {
    assert_js_module_error!(
        "
pub type AppError {
  Missing(Nil)
}

pub fn main(r: Result(Int, Nil)) -> Result(Int, AppError) {
  Ok(r? + 1)
}
"
    );
}

#[test]
fn try_does_not_convert_when_the_from_variant_has_other_type_arguments() {
    assert_js_module_error!(
        "
pub type Inner(a) { Inner(a) }

pub type AppError {
  @from
  Wrapped(Inner(Int))
}

pub fn main(r: Result(Int, Inner(String))) -> Result(Int, AppError) {
  Ok(r? + 1)
}
"
    );
}

#[test]
fn try_does_not_convert_in_two_steps() {
    assert_js_module_error!(
        "
pub type Low { Low }

pub type Middle {
  @from
  Middle(Low)
}

pub type High {
  @from
  High(Middle)
}

pub fn main(r: Result(Int, Low)) -> Result(Int, High) {
  Ok(r? + 1)
}
"
    );
}

#[test]
fn from_variant_without_a_field() {
    assert_js_module_error!(
        "
pub type AppError {
  @from
  Missing
}
"
    );
}

#[test]
fn from_variant_with_two_fields() {
    assert_js_module_error!(
        "
pub type AppError {
  @from
  Missing(Nil, String)
}
"
    );
}

#[test]
fn from_variant_with_a_type_variable_field() {
    assert_js_module_error!(
        "
pub type AppError(a) {
  @from
  Wrapped(a)
}
"
    );
}

#[test]
fn two_from_variants_for_one_type() {
    assert_js_module_error!(
        "
pub type AppError {
  @from
  Missing(Nil)
  @from
  Unknown(reason: Nil)
}
"
    );
}

#[test]
fn try_does_not_convert_with_a_from_variant_of_an_opaque_type_of_another_module() {
    let src = "
import errors.{type AppError}

pub fn main(r: Result(Int, Nil)) -> Result(Int, AppError) {
  Ok(r? + 1)
}
";
    let error = crate::type_::tests::module_error_with_target(
        src,
        vec![(
            "thepackage",
            "errors",
            "
pub opaque type AppError {
  @from
  Missing(Nil)
}
",
        )],
        crate::build::Target::JavaScript,
    );
    assert!(error.contains("Error type mismatch"), "{error}");
}
