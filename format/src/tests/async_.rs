// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

use crate::{assert_format, assert_format_rewrite};

#[test]
fn async_function() {
    assert_format!(
        "async fn main() {
  await wibble()
}
"
    );
}

#[test]
fn pub_async_function() {
    assert_format!(
        "pub async fn main() -> Int {
  let x = await wibble(1)
  x + 1
}
"
    );
}

#[test]
fn async_anonymous_function() {
    assert_format!(
        "pub fn main() {
  let f = async fn(x) { await x }
  f
}
"
    );
}

#[test]
fn await_call_chain_and_operators() {
    assert_format!(
        "async fn main() {
  await a.b(c).d + await e
}
"
    );
}

#[test]
fn extra_spaces_are_removed() {
    assert_format_rewrite!(
        "pub   async   fn main() { await   wibble() }",
        "pub async fn main() {
  await wibble()
}
"
    );
}

#[test]
fn async_and_await_as_names() {
    assert_format!(
        "pub fn main() {
  let await = 1
  let async = 2
  promise.await(p, fn(x) { x })
  await + async
}
"
    );
}

#[test]
fn await_call_in_plain_fn_inside_async_fn() {
    assert_format!(
        "async fn main() {
  fn(a) { await(a) }
}
"
    );
}

#[test]
fn postfix_await_is_unchanged() {
    assert_format!(
        "async fn main() {
  let a = f(x).await?
  let b = get(id).await?.name
  let c =
    case p {
      x -> x
    }.await
  let d = { p }.await
  let e =
    a_function_with_a_long_name(first_argument_here, second_argument_here).await?
  let g =
    a_function_with_a_long_name(
      first_argument_here,
      second_argument_here,
      third_one,
    ).await?
  Ok(a)
}
"
    );
}
