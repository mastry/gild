// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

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
