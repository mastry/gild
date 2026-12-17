// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

export function main(x) {
  return "Hello from the nested JavaScript native module!";
}

export function main2(x) {
  return "Hello again from the nested JavaScript native module!";
}

// Gleam values by fixed names, which the build rewrites to relative paths
// when it copies this file.
import { Result$Ok } from "#gild/prelude";
import { Option$Some } from "#gild/option";

export function ok_one() {
  return Result$Ok(1);
}

export function some_x() {
  return Option$Some("x");
}

import { greeting } from "#app/greeting";

export function app_greeting() {
  return greeting;
}
