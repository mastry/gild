// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { toList } from "../../gleam.mjs";

// `fetch.gleam` calls these through `promise.try_js`, so a throw becomes an
// `Error`.
export function fetch_raw(url, method, headers, body, has_body) {
  const init = { method, headers: headers.toArray() };
  if (has_body) init.body = body;
  return globalThis.fetch(url, init);
}

export const identity = (value) => value;

export function bits_to_bytes(bits) {
  return Uint8Array.from({ length: bits.byteSize }, (_, i) => bits.byteAt(i));
}

export function status(response) {
  return response.status;
}

export function headers(response) {
  return toList([...response.headers]);
}
