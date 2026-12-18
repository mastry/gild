// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Runtime behaviour of postfix `?`.

@external(javascript, "./async_ffi.mjs", "record")
fn record(entry: String) -> Nil

@external(javascript, "./async_ffi.mjs", "takeLog")
fn take_log() -> String

@external(javascript, "./async_ffi.mjs", "isRejected")
fn is_rejected(promise: Promise(a)) -> Promise(Bool)

fn side(entry: String, value: a) -> a {
  record(entry)
  value
}

fn parse(s: String) -> Result(Int, String) {
  case s {
    "1" -> Ok(1)
    "2" -> Ok(2)
    _ -> Error("bad: " <> s)
  }
}

fn add(a: String, b: String) -> Result(Int, String) {
  let x = parse(a)?
  let y = parse(b)?
  Ok(x + y)
}

pub fn ok_values_continue_test() {
  assert add("1", "2") == Ok(3)
}

pub fn first_error_returns_early_test() {
  assert add("x", "y") == Error("bad: x")
  assert add("1", "y") == Error("bad: y")
}

fn tail(s: String) -> Result(Int, String) {
  Ok(parse(s)?)
}

pub fn try_in_tail_position_test() {
  assert tail("2") == Ok(2)
  assert tail("z") == Error("bad: z")
}

fn in_arguments(s: String) -> Result(#(Int, Int, Int), String) {
  Ok(#(side("a", 1), parse(side("b", s))?, side("c", 3)))
}

pub fn evaluation_order_in_arguments_test() {
  let _ = take_log()
  assert in_arguments("2") == Ok(#(1, 2, 3))
  assert take_log() == "a,b,c"
  assert in_arguments("z") == Error("bad: z")
  assert take_log() == "a,b"
}

fn in_block(s: String) -> Result(#(Int, Int), String) {
  Ok(
    #(side("a", 1), {
      let n = parse(s)?
      side("b", n)
    }),
  )
}

pub fn try_inside_a_block_in_a_strict_position_test() {
  let _ = take_log()
  assert in_block("1") == Ok(#(1, 1))
  assert take_log() == "a,b"
  assert in_block("z") == Error("bad: z")
  assert take_log() == "a"
}

fn in_case(flag: Bool, s: String) -> Result(Int, String) {
  case flag {
    True -> Ok(parse(s)? + 10)
    False -> Ok(0)
  }
}

pub fn try_in_a_case_clause_only_runs_when_matched_test() {
  assert in_case(False, "z") == Ok(0)
  assert in_case(True, "1") == Ok(11)
  assert in_case(True, "z") == Error("bad: z")
}

pub fn try_in_an_anonymous_function_returns_from_it_test() {
  let f = fn(s) { Ok(parse(s)? * 2) }
  assert f("2") == Ok(4)
  assert f("z") == Error("bad: z")
}

fn double(n: Int) -> Int {
  n * 2
}

fn piped(s: String) -> Result(Int, String) {
  Ok(s |> parse? |> double)
}

pub fn try_after_a_pipe_step_test() {
  assert piped("2") == Ok(4)
  assert piped("z") == Error("bad: z")
}

async fn fetch(s: String) -> Result(Int, String) {
  parse(s)
}

async fn fetch_twice(a: String, b: String) -> Result(Int, String) {
  let x = fetch(a).await?
  let y = fetch(b).await?
  Ok(x + y)
}

pub async fn try_with_await_test() {
  assert fetch_twice("1", "2").await == Ok(3)
  assert fetch_twice("1", "z").await == Error("bad: z")
}

async fn async_in_block(s: String) -> Result(#(Int, Int), String) {
  Ok(
    #(side("a", 1), {
      let n = fetch(s).await?
      side("b", n)
    }),
  )
}

pub async fn try_inside_an_async_block_in_a_strict_position_test() {
  let _ = take_log()
  assert async_in_block("2").await == Ok(#(1, 2))
  assert async_in_block("z").await == Error("bad: z")
  assert take_log() == "a,b,a"
}

async fn crash_after_try(s: String) -> Result(Int, String) {
  let _ = #(side("a", 1), parse(s)?)
  panic as "crash"
}

pub async fn panics_still_reject_test() {
  let _ = take_log()
  assert is_rejected(crash_after_try("1")).await
  assert !is_rejected(crash_after_try("z")).await
  let _ = take_log()
}

fn crash_in_strict_position(s: String) -> Result(Int, String) {
  let _ = #(parse(s)?, side("a", 1))
  panic as "crash"
}

pub fn panics_pass_through_the_try_catch_test() {
  assert crash_in_strict_position("z") == Error("bad: z")
}

// `?` in an argument or operand with nothing before it that has side
// effects is hoisted and returns early; these check the results match.

fn after_pure_arguments(x: Int, s: String) -> Result(#(Int, Int, Int), String) {
  Ok(#(x, parse(s)?, side("after", 3)))
}

pub fn try_after_pure_arguments_test() {
  let _ = take_log()
  assert after_pure_arguments(7, "1") == Ok(#(7, 1, 3))
  assert take_log() == "after"
  assert after_pure_arguments(7, "z") == Error("bad: z")
  assert take_log() == ""
}

fn in_right_operand(total: Int, s: String) -> Result(Int, String) {
  Ok(total + parse(s)?)
}

pub fn try_in_a_right_operand_test() {
  assert in_right_operand(10, "2") == Ok(12)
  assert in_right_operand(10, "z") == Error("bad: z")
}

fn after_impure_operand(s: String) -> Result(Int, String) {
  Ok(side("left", 10) + parse(s)?)
}

pub fn try_after_an_operand_with_side_effects_test() {
  let _ = take_log()
  assert after_impure_operand("z") == Error("bad: z")
  assert take_log() == "left"
}

fn and_then_parse(a: Bool, s: String) -> Result(Bool, String) {
  Ok(a && parse(s)? == 1)
}

pub fn try_on_the_right_of_and_only_runs_when_needed_test() {
  assert and_then_parse(False, "z") == Ok(False)
  assert and_then_parse(True, "1") == Ok(True)
  assert and_then_parse(True, "z") == Error("bad: z")
}

fn sum_parsed(items: List(String), total: Int) -> Result(Int, String) {
  case items {
    [] -> Ok(total)
    [first, ..rest] -> sum_parsed(rest, total + parse(first)?)
  }
}

pub fn try_in_a_tail_call_argument_test() {
  assert sum_parsed(["1", "2", "1"], 0) == Ok(4)
  assert sum_parsed(["1", "z", "2"], 0) == Error("bad: z")
}

// `@from`: `?` wraps the error in the variant of the function's error type.

type Problem {
  @from
  Unparsed(reason: String)
  @from
  Missing(Nil)
  TooBig
}

fn first(items: List(Int)) -> Result(Int, Nil) {
  case items {
    [item, ..] -> Ok(item)
    [] -> Error(Nil)
  }
}

fn parse_small(s: String) -> Result(Int, Problem) {
  let n = parse(s)?
  case n > 1 {
    True -> Error(TooBig)
    False -> Ok(n)
  }
}

pub fn try_wraps_the_error_in_a_from_variant_test() {
  assert parse_small("1") == Ok(1)
  assert parse_small("2") == Error(TooBig)
  assert parse_small("z") == Error(Unparsed("bad: z"))
}

fn parse_and_first(s: String, items: List(Int)) -> Result(Int, Problem) {
  let a = parse(s)?
  let b = first(items)?
  let c = parse_small(s)?
  Ok(a + b + c)
}

pub fn try_wraps_errors_of_several_types_test() {
  assert parse_and_first("1", [5]) == Ok(7)
  assert parse_and_first("z", [5]) == Error(Unparsed("bad: z"))
  assert parse_and_first("1", []) == Error(Missing(Nil))
  assert parse_and_first("2", [5]) == Error(TooBig)
}

fn wrap_after_side_effect(s: String, items: List(Int)) -> Result(Int, Problem) {
  Ok(side("left", 10) + parse(s)? + first(items)?)
}

pub fn try_wraps_the_error_when_it_throws_test() {
  let _ = take_log()
  assert wrap_after_side_effect("1", [5]) == Ok(16)
  assert wrap_after_side_effect("z", [5]) == Error(Unparsed("bad: z"))
  assert wrap_after_side_effect("1", []) == Error(Missing(Nil))
  assert take_log() == "left,left,left"
}

fn wrap_in_anonymous_function(s: String) -> Result(Int, Problem) {
  let convert = fn(s) -> Result(Int, Problem) { Ok(parse(s)? + 1) }
  convert(s)
}

pub fn try_wraps_the_error_in_an_anonymous_function_test() {
  assert wrap_in_anonymous_function("1") == Ok(2)
  assert wrap_in_anonymous_function("z") == Error(Unparsed("bad: z"))
}
