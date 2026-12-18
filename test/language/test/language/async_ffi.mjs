// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

export function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

// Resolves to whether the promise rejected. Never rejects itself.
export function isRejected(promise) {
  return promise.then(
    () => false,
    () => true,
  );
}

const log = [];

export function record(entry) {
  log.push(entry);
}

export function takeLog() {
  return log.splice(0, log.length).join(",");
}

// A value of the external type `Task`: a promise.
export function makeTask(value) {
  return Promise.resolve(value);
}

// Rejects unless the task is still the promise that `makeTask` made.
export function taskValue(task) {
  if (!(task instanceof Promise)) {
    return Promise.reject(new globalThis.Error("the task is not a promise"));
  }
  return task;
}
