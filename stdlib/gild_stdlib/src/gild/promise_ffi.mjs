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
  return promiseFromJs(pending);
}
