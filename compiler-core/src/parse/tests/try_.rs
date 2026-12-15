// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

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
fn await_applies_before_the_first_try() {
    assert_parse_module!("async fn main() { await get(a)?.name }");
}

#[test]
fn try_inside_await_arguments() {
    assert_parse_module!("async fn main() { await f(g()?) }");
}

#[test]
fn try_inside_a_block_after_await() {
    assert_parse_module!("async fn main() { await { g()? } }");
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
