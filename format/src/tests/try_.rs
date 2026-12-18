// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

use crate::{assert_format, assert_format_rewrite};

#[test]
fn try_in_call_chains() {
    assert_format!(
        "pub fn main(x) {
  let a = f(x)?
  let b = get(a)?.name
  let c = t?.0
  Ok(#(a, b, c))
}
"
    );
}

#[test]
fn try_with_await() {
    assert_format!(
        "pub async fn main(a) {
  let b = get(a).await?.name
  Ok(b)
}
"
    );
}

#[test]
fn await_keeps_the_block_around_a_try() {
    assert_format!(
        "pub async fn main() {
  let c = { g()? }.await
  let d = { y.k()?.z() }.await
  Ok(#(c, d))
}
"
    );
}

#[test]
fn try_in_pipes_and_negation() {
    assert_format!(
        "pub fn main(x) {
  let e = x |> parse? |> h
  let d = !check(e)?
  Ok(d)
}
"
    );
}

#[test]
fn space_before_try_is_removed() {
    assert_format_rewrite!(
        "pub fn main(x) {
  f(x) ?
}
",
        "pub fn main(x) {
  f(x)?
}
"
    );
}

#[test]
fn from_variants() {
    assert_format!(
        r#"pub type AppError {
  /// The input couldn't be parsed.
  @from
  Parse(ParseError)
  @deprecated("Use Parse")
  @from
  Message(reason: String)
  Other
}
"#
    );
}

#[test]
fn from_attribute_goes_on_its_own_line() {
    assert_format_rewrite!(
        "pub type AppError {
  @from Parse(ParseError)
}
",
        "pub type AppError {
  @from
  Parse(ParseError)
}
"
    );
}
