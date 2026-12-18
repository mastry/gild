// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Postfix `?`. It's part of the call chain, and `await` applies to the
//! chain before the first `?`.

#[test]
fn try_after_a_call() {
    assert_parse!("f(x)?");
}

#[test]
fn try_in_the_middle_of_a_call_chain() {
    assert_parse!("get(a)?.name");
}

#[test]
fn postfix_await_then_try_then_field() {
    assert_parse_module!("async fn main() { get(a).await?.name }");
}

#[test]
fn try_in_arguments_of_awaited_call() {
    assert_parse_module!("async fn main() { f(g()?).await }");
}

#[test]
fn try_inside_an_awaited_block() {
    assert_parse_module!("async fn main() { { g()? }.await }");
}

#[test]
fn negation_applies_after_try() {
    assert_parse!("!check(b)?");
}

#[test]
fn try_after_a_pipe_step() {
    assert_parse!("x |> parse? |> h");
}

#[test]
fn try_without_a_value() {
    assert_error!("?");
}

#[test]
fn from_attribute_on_a_variant() {
    assert_parse_module!(
        "
type AppError {
  @from
  Parse(ParseError)
  Other
}
"
    );
}

#[test]
fn from_attribute_on_a_function() {
    assert_module_error!(
        "
@from
fn main() { 1 }
"
    );
}

#[test]
fn from_attribute_on_a_type() {
    assert_module_error!(
        "
@from
type AppError { Parse(ParseError) }
"
    );
}

#[test]
fn from_attribute_twice() {
    assert_module_error!(
        "
type AppError {
  @from
  @from
  Parse(ParseError)
}
"
    );
}
