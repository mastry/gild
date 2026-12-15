// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import { BitArray, Result$Ok, Result$Error, toList } from "../gleam.mjs";

// Every failure, including one thrown before the request is sent (an invalid
// header, a body on a GET request), is a rejection, so `promise.from_js`
// turns it into an `Error`.
export function fetch_raw(url, method, headers, body, has_body) {
  try {
    const init = { method, headers: headers.toArray() };
    if (has_body) init.body = body;
    return globalThis.fetch(url, init);
  } catch (error) {
    return Promise.reject(error);
  }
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

export function read_text(response) {
  try {
    return response.text();
  } catch (error) {
    return Promise.reject(error);
  }
}

export async function read_bytes(response) {
  const buffer = await response.arrayBuffer();
  return new BitArray(new Uint8Array(buffer));
}

export function parse_json(text) {
  try {
    return Result$Ok(JSON.parse(text));
  } catch (error) {
    return Result$Error(error);
  }
}
