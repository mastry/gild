// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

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
  let b = await get(a)?.name
  Ok(b)
}
"
    );
}

#[test]
fn await_keeps_the_block_around_a_try() {
    assert_format!(
        "pub async fn main() {
  let c = await { g()? }
  let d = await { y.k()?.z() }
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
