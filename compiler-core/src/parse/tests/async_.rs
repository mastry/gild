// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! `async fn` and `await`. Both are contextual keywords: outside the places
//! where they act as keywords they are ordinary names.

#[test]
fn async_module_function() {
    assert_parse_module!("pub async fn main() { await wibble() }");
}

#[test]
fn async_anonymous_function() {
    assert_parse!("async fn(x) { await x }");
}

#[test]
fn await_binds_to_the_whole_call_chain() {
    assert_parse_module!("async fn main() { await a.b(c).d }");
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
fn await_without_a_value() {
    assert_module_error!("async fn main() { await }");
}

#[test]
fn pub_async_without_fn() {
    assert_module_error!("pub async main() { 1 }");
}
