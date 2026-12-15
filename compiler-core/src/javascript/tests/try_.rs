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

// An argument or operand can be hoisted when nothing evaluated before it has
// side effects, so `?` there returns early instead of throwing.

#[test]
fn try_in_the_first_argument_of_a_constructor_returns_early() {
    assert_js!(
        "
fn parse(s: String) -> Result(Int, Nil) { Ok(1) }

pub fn main(s: String) -> Result(Int, Nil) {
  Ok(parse(s)?)
}
"
    );
}

#[test]
fn try_after_arguments_without_side_effects_returns_early() {
    assert_js!(
        "
fn add(a: Int, b: Int, c: #(Int, Int)) -> Int { a + b + c.0 }

pub fn main(x: Int, r: Result(Int, Nil)) -> Result(Int, Nil) {
  Ok(add(x, r?, #(x, 1)))
}
"
    );
}

#[test]
fn try_in_the_right_operand_returns_early() {
    assert_js!(
        "
pub fn main(total: Int, r: Result(Int, Nil)) -> Result(Int, Nil) {
  Ok(total + r?)
}
"
    );
}

#[test]
fn try_after_an_operand_with_side_effects_throws() {
    assert_js!(
        "
fn side(x) { x }

pub fn main(r: Result(Int, Nil)) -> Result(Int, Nil) {
  Ok(side(1) + r?)
}
"
    );
}

#[test]
fn try_on_the_right_of_a_short_circuit_operator_throws() {
    assert_js!(
        "
pub fn main(a: Bool, r: Result(Bool, Nil)) -> Result(Bool, Nil) {
  Ok(a && r?)
}
"
    );
}

#[test]
fn try_in_a_tail_call_argument_returns_early() {
    assert_js!(
        "
pub fn count(n: Int, r: Result(Int, Nil)) -> Result(Int, Nil) {
  case n {
    0 -> Ok(0)
    _ -> count(n - r?, r)
  }
}
"
    );
}
