// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { toList } from "../gleam.mjs";

export function of(list) {
  return Uint8Array.from(list.toArray());
}

export function set(array, index, value) {
  array[index] = value;
  return undefined;
}

export function to_list(array) {
  return toList(Array.from(array));
}

export function subarray(array, start, end) {
  return array.subarray(start, end);
}

// Like Node's Buffer, whose deprecated `slice` returns a view that shares
// memory instead of a copy.
class SharingSliceArray extends Uint8Array {
  slice(start, end) {
    return this.subarray(start, end);
  }
}

export function sharing_slice_array(list) {
  return SharingSliceArray.from(list.toArray());
}
