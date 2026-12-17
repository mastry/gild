// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { Result$Ok, Result$Error, TryReturn } from "../gleam.mjs";

// Reading a property can throw (a getter or a proxy), and errors are
// often inspected while handling another error, so these never throw.
function property(value, key) {
  if (value === null) return undefined;
  if (typeof value !== "object" && typeof value !== "function") return undefined;
  try {
    return value[key];
  } catch {
    return undefined;
  }
}

function describe(value) {
  try {
    return String(value);
  } catch {
    // `String` throws for objects without a usable `toString`, such as
    // `Object.create(null)`.
    return Object.prototype.toString.call(value);
  }
}

export function message(error) {
  const message = property(error, "message");
  return typeof message === "string" ? message : describe(error);
}

export function name(error) {
  if (error === null) return "null";
  const name = property(error, "name");
  return typeof name === "string" ? name : typeof error;
}

export function stack(error) {
  const stack = property(error, "stack");
  return typeof stack === "string" ? Result$Ok(stack) : Result$Error(undefined);
}

export function cause(error) {
  if (error === null || (typeof error !== "object" && typeof error !== "function")) {
    return Result$Error(undefined);
  }
  try {
    return "cause" in error ? Result$Ok(error.cause) : Result$Error(undefined);
  } catch {
    return Result$Error(undefined);
  }
}

export const identity = (value) => value;

// Gleam crashes (`panic`, `todo`, `assert`, `let assert`) are errors with a
// `gleam_error` property; they stay crashes. `TryReturn` is how `?` leaves a
// function and must reach that function's own `catch`.
export function isGleamControlFlow(error) {
  return (
    error instanceof TryReturn ||
    (error instanceof globalThis.Error && typeof error.gleam_error === "string")
  );
}

export function try_(run) {
  try {
    return Result$Ok(run());
  } catch (error) {
    if (isGleamControlFlow(error)) throw error;
    return Result$Error(error);
  }
}
