// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! `async fn` and `.await`. `async` is a keyword only directly before `fn`.
//! `await` is always an ordinary name: `value.await` parses as field access,
//! and the type checker decides it is an await. A prefix `await value` is a
//! syntax error that shows the postfix form.

use crate::parse::error::ParseErrorType;

#[test]
fn async_module_function() {
    assert_parse_module!("pub async fn main() { wibble().await }");
}

#[test]
fn async_anonymous_function() {
    assert_parse!("async fn(x) { x.await }");
}

#[test]
fn async_fn_postfix_await() {
    assert_parse_module!("async fn main() { f().await? }");
}

#[test]
fn await_is_a_name_outside_async_functions() {
    assert_parse!("await(x)");
}

#[test]
fn async_is_a_name_when_not_before_fn() {
    assert_parse!("async");
}

#[test]
fn await_is_a_name_in_a_plain_fn_nested_in_an_async_fn() {
    assert_parse_module!("async fn main() { fn() { await(1) } }");
}

#[test]
fn await_is_a_name() {
    assert_parse_module!("fn main() { let await = 1 await }");
}

#[test]
fn await_alone_is_a_name_in_an_async_fn() {
    assert_parse_module!("async fn main() { await }");
}

#[test]
fn await_call_is_a_call() {
    assert_parse_module!("async fn main() { await(1) }");
}

#[test]
fn prefix_await_is_an_error() {
    assert_module_error!("async fn main() { await f() }");
}

#[test]
fn prefix_await_outside_async_is_an_error() {
    assert_module_error!("fn main() { await f() }");
}

#[test]
fn prefix_await_operand_stops_before_try() {
    let src = "async fn main() { await f()?.x }";
    let error =
        crate::parse::parse_module("test".into(), src, &crate::warning::WarningEmitter::null())
            .expect_err("prefix await");
    let ParseErrorType::PrefixAwait { operand } = *error.error else {
        panic!("unexpected error: {error:?}");
    };
    assert_eq!(&src[operand.start as usize..operand.end as usize], "f()");
    assert_eq!(
        &src[error.location.start as usize..error.location.end as usize],
        "await"
    );
}

#[test]
fn pub_async_without_fn() {
    assert_module_error!("pub async main() { 1 }");
}
