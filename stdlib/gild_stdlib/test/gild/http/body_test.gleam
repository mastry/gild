// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/http/body.{type Body}
import gild/js_error
import gleam/dynamic/decode

// A JavaScript `Request`, as a server receives one, with a text body.
@external(javascript, "./body_test_ffi.mjs", "request_with_text")
fn request_with_text(text: String) -> Body

// A JavaScript `Request` with a binary body.
@external(javascript, "./body_test_ffi.mjs", "request_with_bytes")
fn request_with_bytes(bytes: BitArray) -> Body

// A JavaScript `Response` with a text body.
@external(javascript, "./body_test_ffi.mjs", "response_with_text")
fn response_with_text(text: String) -> Body

// An object without the body methods, so reading it throws synchronously.
@external(javascript, "./body_test_ffi.mjs", "not_a_body")
fn not_a_body() -> Body

pub async fn request_text_test() -> Nil {
  assert await body.text(request_with_text("hello")) == Ok("hello")
}

pub async fn response_text_test() -> Nil {
  assert await body.text(response_with_text("hello")) == Ok("hello")
}

pub async fn request_bits_test() -> Nil {
  assert await body.bits(request_with_bytes(<<0, 1, 2, 255>>))
    == Ok(<<0, 1, 2, 255>>)
}

pub async fn request_json_test() -> Nil {
  let assert Ok(json) =
    await body.json(request_with_text("{\"name\":\"gild\",\"n\":1}"))
  let decoder = {
    use name <- decode.field("name", decode.string)
    use n <- decode.field("n", decode.int)
    decode.success(#(name, n))
  }
  assert decode.run(json, decoder) == Ok(#("gild", 1))
}

pub async fn invalid_json_test() -> Nil {
  let assert Error(body.InvalidJson(reason)) =
    await body.json(request_with_text("{nope"))
  assert js_error.name(reason) == "SyntaxError"
  Nil
}

pub async fn read_twice_test() -> Nil {
  let request = request_with_text("hello")
  let assert Ok(_) = await body.text(request)
  let assert Error(body.ReadError(_)) = await body.text(request)
  Nil
}

pub async fn synchronous_throw_is_read_error_test() -> Nil {
  let assert Error(body.ReadError(_)) = await body.text(not_a_body())
  let assert Error(body.ReadError(_)) = await body.bits(not_a_body())
  Nil
}
