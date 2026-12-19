// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

// Engines compare two string literals by pointer, but have to look at the
// contents of strings made while the program runs. The benchmarks need each
// string to be of the kind that it would be in a real program.

// Returns a copy like a string read from a file or a request.
export function from_input(string) {
  return new TextDecoder().decode(new TextEncoder().encode(string));
}

// Returns the string as the engine would store it for a literal. Property names
// are stored in the same way.
export function as_literal(string) {
  return Object.keys({ [string]: true })[0];
}
