// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//// Conversion between `BitArray` and JavaScript's `Uint8Array`, for passing
//// bytes to and from JavaScript code.
////
//// The conversions share memory instead of copying, so they cost nothing
//// however large the data. A `BitArray` must never change, so after a
//// conversion JavaScript code must not write to the `Uint8Array`: a write
//// would change the `BitArray` too. Call `copy` first when JavaScript will
//// keep writing to the buffer.
////
//// ```gleam
//// import gild/uint8_array.{type Uint8Array}
////
//// @external(javascript, "./ffi.mjs", "readFile")
//// fn read_file(path: String) -> Uint8Array
////
//// pub fn load(path: String) -> BitArray {
////   read_file(path) |> uint8_array.to_bit_array
//// }
//// ```

/// A JavaScript `Uint8Array`.
pub type Uint8Array

/// Returns the bytes of a bit array as a `Uint8Array`.
///
/// Returns an error if the bit array is not a whole number of bytes.
///
/// The result shares memory with the bit array, except when the bit array
/// starts part-way through a byte (for example, a slice taken at a bit
/// offset): its bytes are then copied into a new array.
///
@external(javascript, "./uint8_array_ffi.mjs", "from_bit_array")
pub fn from_bit_array(bits: BitArray) -> Result(Uint8Array, Nil)

/// Returns a bit array holding the bytes of a `Uint8Array`, sharing its
/// memory. Do not write to the array afterwards.
///
@external(javascript, "./uint8_array_ffi.mjs", "to_bit_array")
pub fn to_bit_array(array: Uint8Array) -> BitArray

/// Returns a new `Uint8Array` with the same bytes and its own memory.
///
@external(javascript, "./uint8_array_ffi.mjs", "copy")
pub fn copy(array: Uint8Array) -> Uint8Array
