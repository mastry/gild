// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import { BitArray, Result$Ok, Result$Error } from "../../gleam.mjs";

// `body.gleam` calls these through `promise.try_js`, so a throw becomes an
// `Error`.
export function read_text(body) {
  return body.text();
}

export async function read_bytes(body) {
  const buffer = await body.arrayBuffer();
  return new BitArray(new Uint8Array(buffer));
}

export function parse_json(text) {
  try {
    return Result$Ok(JSON.parse(text));
  } catch (error) {
    return Result$Error(error);
  }
}
