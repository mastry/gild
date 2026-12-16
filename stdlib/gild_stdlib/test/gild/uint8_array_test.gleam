// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gleam/result
import gild/uint8_array.{type Uint8Array}

@external(javascript, "./uint8_array_test_ffi.mjs", "of")
fn of(bytes: List(Int)) -> Uint8Array

@external(javascript, "./uint8_array_test_ffi.mjs", "set")
fn set(array: Uint8Array, index: Int, value: Int) -> Nil

@external(javascript, "./uint8_array_test_ffi.mjs", "to_list")
fn to_list(array: Uint8Array) -> List(Int)

@external(javascript, "./uint8_array_test_ffi.mjs", "subarray")
fn subarray(array: Uint8Array, start: Int, end: Int) -> Uint8Array

@external(javascript, "./uint8_array_test_ffi.mjs", "sharing_slice_array")
fn sharing_slice_array(bytes: List(Int)) -> Uint8Array

pub fn round_trip_test() {
  assert uint8_array.to_bit_array(of([1, 2, 3])) == <<1, 2, 3>>
  assert uint8_array.from_bit_array(<<1, 2, 3>>) |> result.map(to_list)
    == Ok([1, 2, 3])
}

pub fn empty_test() {
  assert uint8_array.to_bit_array(of([])) == <<>>
  assert uint8_array.from_bit_array(<<>>) |> result.map(to_list) == Ok([])
}

pub fn not_whole_bytes_test() {
  assert uint8_array.from_bit_array(<<1:3>>) == Error(Nil)
  assert uint8_array.from_bit_array(<<1, 2:4>>) == Error(Nil)
}

pub fn to_bit_array_shares_memory_test() {
  let array = of([1, 2])
  let bits = uint8_array.to_bit_array(array)
  set(array, 0, 9)
  assert bits == <<9, 2>>
}

pub fn from_bit_array_shares_memory_test() {
  let bits = uint8_array.to_bit_array(of([1, 2]))
  let assert Ok(array) = uint8_array.from_bit_array(bits)
  set(array, 0, 9)
  assert bits == <<9, 2>>
}

pub fn unaligned_slice_copies_test() {
  let assert <<_:4, rest:bytes-size(2), _:4>> = <<0x12, 0x34, 0x56>>
  assert uint8_array.from_bit_array(rest) |> result.map(to_list)
    == Ok([0x23, 0x45])
}

pub fn aligned_slice_test() {
  let assert <<_:8, rest:bytes-size(2), _:8>> = <<1, 2, 3, 4>>
  assert uint8_array.from_bit_array(rest) |> result.map(to_list) == Ok([2, 3])
}

pub fn subarray_view_test() {
  let view = subarray(of([1, 2, 3, 4]), 1, 3)
  assert uint8_array.to_bit_array(view) == <<2, 3>>
}

pub fn copy_does_not_share_test() {
  let array = of([1, 2])
  let copied = uint8_array.copy(array)
  set(array, 0, 9)
  assert to_list(copied) == [1, 2]
}

pub fn copy_of_subclass_does_not_share_test() {
  let array = sharing_slice_array([1, 2])
  let copied = uint8_array.copy(array)
  set(array, 0, 9)
  assert to_list(copied) == [1, 2]
}
