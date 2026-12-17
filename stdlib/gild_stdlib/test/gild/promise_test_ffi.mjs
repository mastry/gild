// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

export const js_resolve = (value) => Promise.resolve(value);
export const js_reject = (reason) => Promise.reject(reason);
export const then = (promise, callback) => promise.then(callback);
export const is_rejecting = (promise) =>
  promise.then(
    () => false,
    () => true,
  );
export const js_throw_error = (message) => {
  throw new Error(message);
};
export const js_throw_value = (value) => {
  throw value;
};
// Records that the thunk ran before `try_js` returned.
let calls = 0;
export const count_call = () => {
  calls += 1;
  return Promise.resolve(calls);
};
export const call_count = () => calls;
export const js_not_a_promise = () => undefined;
