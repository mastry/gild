// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! `@external(javascript, method: "name")` and the other binding forms, using
//! JavaScript built-ins only, so there is no FFI file.

import gleam/javascript/array.{type Array}
import gleam/list

type Date

type Thing

@external(javascript, new: "Date")
fn new_date(milliseconds: Int) -> Date

@external(javascript, method: "getTime")
fn get_time(date: Date) -> Int

@external(javascript, global: "Math.max", variadic: True)
fn max(values: Array(Int)) -> Int

@external(javascript, get: "length")
fn length(text: String) -> Int

@external(javascript, new: "Object")
fn new_thing() -> Thing

@external(javascript, set: "x")
fn set_x(thing: Thing, x: Int) -> Nil

@external(javascript, get: "x")
fn get_x(thing: Thing) -> Int

@external(javascript, global: "String.fromCharCode", variadic: True)
fn from_char_codes(first: Int, rest: Array(Int)) -> String

pub fn new_and_method_test() {
  assert get_time(new_date(86_400_000)) == 86_400_000
}

pub fn variadic_global_test() {
  assert max(array.from_list([3, 9, 4])) == 9
}

pub fn variadic_after_fixed_arguments_test() {
  assert from_char_codes(72, array.from_list([105, 33])) == "Hi!"
}

pub fn get_test() {
  assert length("abc") == 3
}

pub fn set_and_get_test() {
  let thing = new_thing()
  assert set_x(thing, 5) == Nil
  assert get_x(thing) == 5
}

pub fn binding_used_as_a_value_test() {
  assert list.map(["a", "bb"], length) == [1, 2]
}

// A binding named like the global it calls must call the global, not itself.
@external(javascript, global: "atob")
fn atob(text: String) -> String

pub fn global_named_like_the_function_test() {
  assert atob("SGk=") == "Hi"
}
