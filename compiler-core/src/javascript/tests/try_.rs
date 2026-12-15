// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! JavaScript generated for postfix `?`.
//!
//! Where statements can be added before the current one, `?` returns the
//! `Error` early. In strict positions and inside IIFEs it calls
//! `$tryOrThrow`, and the function gets a `try`/`catch`.

use crate::assert_js;

#[test]
fn try_in_let_assignments_returns_early() {
    assert_js!(
        "
fn parse(s: String) -> Result(Int, Nil) { Ok(1) }

pub fn add(a, b) {
  let x = parse(a)?
  let y = parse(b)?
  Ok(x + y)
}
"
    );
}

#[test]
fn try_in_tail_position() {
    assert_js!(
        "
pub fn main(r: Result(Int, Nil)) -> Result(Int, Nil) {
  let x = r?
  r
}
"
    );
}

#[test]
fn try_in_call_arguments_throws() {
    assert_js!(
        "
fn side(x) { x }

pub fn main(r: Result(Int, Nil)) {
  Ok(#(side(1), r?, side(3)))
}
"
    );
}

#[test]
fn try_in_a_block_in_a_strict_position_throws() {
    assert_js!(
        "
fn side(x) { x }

pub fn main(r: Result(Int, Nil)) {
  Ok(#(side(1), { let x = r? x + 1 }))
}
"
    );
}

#[test]
fn try_in_a_case_clause() {
    assert_js!(
        "
pub fn main(flag, r: Result(Int, Nil)) {
  case flag {
    True -> {
      let x = r?
      Ok(x)
    }
    False -> Ok(0)
  }
}
"
    );
}

#[test]
fn try_in_an_anonymous_function() {
    assert_js!(
        "
pub fn main() {
  fn(r: Result(Int, Nil)) {
    let x = r?
    Ok(x + 1)
  }
}
"
    );
}

#[test]
fn try_after_a_pipe_step() {
    assert_js!(
        "
fn parse(s: String) -> Result(Int, Nil) { Ok(1) }

fn double(x) { x * 2 }

pub fn main(s) {
  let x = s |> parse? |> double
  Ok(x)
}
"
    );
}

#[test]
fn try_with_await() {
    assert_js!(
        "
async fn fetch(s: String) -> Result(Int, Nil) { Ok(1) }

pub async fn main(s) {
  let x = await fetch(s)?
  Ok(x)
}
"
    );
}

#[test]
fn throwing_try_in_an_async_function() {
    assert_js!(
        "
async fn fetch(s: String) -> Result(Int, Nil) { Ok(1) }

fn side(x) { x }

pub async fn main(s) {
  Ok(#(side(1), await fetch(s)?))
}
"
    );
}

#[test]
fn try_in_a_tail_recursive_function() {
    assert_js!(
        "
pub fn sum(list: List(Result(Int, Nil)), total: Int) -> Result(Int, Nil) {
  case list {
    [] -> Ok(total)
    [first, ..rest] -> {
      let n = first?
      sum(rest, total + n)
    }
  }
}
"
    );
}
