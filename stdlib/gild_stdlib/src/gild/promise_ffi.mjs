// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { promiseFromJs, Result$Error } from "../gleam.mjs";
import { isGleamControlFlow } from "./js_error_ffi.mjs";

export { promiseFromJs as from_js };

// Plain JS, not a Gild `async fn`: an `async fn` defers its body to a later
// tick once async calls nest too deeply, and `run` must be called before
// `try_js` returns. A Gleam crash stays a crash, as a rejection.
export function try_js(run) {
  let pending;
  try {
    pending = run();
  } catch (error) {
    if (isGleamControlFlow(error)) return Promise.reject(error);
    return Promise.resolve(Result$Error(error));
  }
  // An FFI function typed `JsPromise` that returns something else is a
  // binding bug; report it as an `Error` rather than crashing on `.then`.
  if (!isThenable(pending)) {
    const error = new TypeError(
      `promise.try_js: the function returned ${describe(pending)}, not a promise`,
    );
    return Promise.resolve(Result$Error(error));
  }
  return promiseFromJs(pending);
}

function isThenable(value) {
  if (value === null) return false;
  if (typeof value !== "object" && typeof value !== "function") return false;
  try {
    return typeof value.then === "function";
  } catch {
    return false;
  }
}

function describe(value) {
  if (value === null) return "null";
  if (typeof value === "object") return "an object";
  return typeof value === "undefined" ? "undefined" : `a ${typeof value}`;
}
