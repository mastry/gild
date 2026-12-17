// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

export function request_with_text(text) {
  return new Request("http://example.com/", { method: "POST", body: text });
}

export function request_with_bytes(bits) {
  const bytes = Uint8Array.from({ length: bits.byteSize }, (_, i) => bits.byteAt(i));
  return new Request("http://example.com/", { method: "POST", body: bytes });
}

export function response_with_text(text) {
  return new Response(text);
}

export function not_a_body() {
  return {};
}
