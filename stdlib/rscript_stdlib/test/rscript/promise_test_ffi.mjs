// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

export const js_resolve = (value) => Promise.resolve(value);
export const js_reject = (reason) => Promise.reject(reason);
export const then = (promise, callback) => promise.then(callback);
export const is_rejecting = (promise) =>
  promise.then(
    () => false,
    () => true,
  );
