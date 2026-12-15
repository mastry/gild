// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

// Each returns what calling it throws.
function caught(run) {
  try {
    run();
  } catch (error) {
    return error;
  }
  throw new Error("expected a throw");
}

export const thrown_error = (message) => caught(() => { throw new Error(message); });
export const thrown_type_error = (message) =>
  caught(() => { throw new TypeError(message); });
export const thrown_string = (text) => caught(() => { throw text; });
export const thrown_number = (n) => caught(() => { throw n; });
export const thrown_null = () => caught(() => { throw null; });
export const thrown_undefined = () => caught(() => { throw undefined; });
export const thrown_bare_object = () => caught(() => { throw Object.create(null); });
export const thrown_with_cause = (message, cause) =>
  caught(() => { throw new Error(message, { cause: new Error(cause) }); });
export const thrown_abort = () =>
  caught(() => { throw new DOMException("stopped", "AbortError"); });
export const thrown_hostile = () =>
  caught(() => {
    throw {
      get message() { throw new Error("no"); },
      get name() { throw new Error("no"); },
      get stack() { throw new Error("no"); },
    };
  });

export function throws_type_error(message) {
  throw new TypeError(message);
}

// Whether running the function throws, so tests can check that a crash gets
// through `js_error.try`.
export function escapes(run) {
  try {
    run();
    return false;
  } catch {
    return true;
  }
}
