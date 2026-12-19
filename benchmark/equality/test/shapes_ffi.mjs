// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

export function same(a, b) {
  return a === b;
}

// Returns a copy like a string read from a file or a request. Engines compare
// two literals by pointer, which would make equal strings look too cheap.
export function from_input(string) {
  return new TextDecoder().decode(new TextEncoder().encode(string));
}
