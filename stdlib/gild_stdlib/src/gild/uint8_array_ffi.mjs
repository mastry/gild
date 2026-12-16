// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { BitArray, Result$Ok, Result$Error } from "../gleam.mjs";

export function from_bit_array(bits) {
  if (bits.bitSize % 8 !== 0) return Result$Error(undefined);
  // The BitArray constructor checks that the buffer holds exactly the bits
  // after the offset, so with no offset it is the bytes themselves.
  if (bits.bitOffset === 0) return Result$Ok(bits.rawBuffer);
  const bytes = new Uint8Array(bits.byteSize);
  for (let i = 0; i < bits.byteSize; i++) bytes[i] = bits.byteAt(i);
  return Result$Ok(bytes);
}

export function to_bit_array(array) {
  return new BitArray(array);
}

export function copy(array) {
  // Not `array.slice()`: Node's Buffer overrides it to return a view that
  // shares memory.
  return new Uint8Array(array);
}
