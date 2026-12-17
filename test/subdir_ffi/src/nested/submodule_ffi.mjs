// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

export function main(x) {
  return "Hello from the nested JavaScript native module!";
}

export function main2(x) {
  return "Hello again from the nested JavaScript native module!";
}

// Gleam values from the build directory's package.json `imports`, which work
// at any directory depth.
import { Result$Ok } from "#gild/prelude";
import { Option$Some } from "#gild/option";

export function ok_one() {
  return Result$Ok(1);
}

export function some_x() {
  return Option$Some("x");
}
