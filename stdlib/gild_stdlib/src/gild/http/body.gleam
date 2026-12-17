//// Read the body of a JavaScript `Request` or `Response`.
////
//// `gild/http/fetch` gives you a `Body` for each response. A server adapter,
//// such as a Cloudflare Worker's, gives you one for each incoming request.
////
//// ```gleam
//// import gleam/http/request.{type Request}
//// import gild/http/body.{type Body}
////
//// pub async fn echo(request: Request(Body)) -> Result(String, body.BodyError) {
////   await body.text(request.body)
//// }
//// ```
////
//// ## For FFI authors
////
//// A `Body` is the JavaScript `Request` or `Response` object itself: any
//// object with the Fetch API's `text()` and `arrayBuffer()` methods. To hand
//// one to Gild code, return the object from an external typed as `Body`:
////
//// ```gleam
//// @external(javascript, "./server_ffi.mjs", "identity")
//// fn to_body(request: JsRequest) -> Body
//// ```

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/js_error.{type JsError}
import gild/promise
import gleam/dynamic.{type Dynamic}
import gleam/result

/// The body of a request or response that hasn't been read yet. Read it with
/// `text`, `bits` or `json`. A body can only be read once.
pub type Body

/// Why a body couldn't be read. Each variant carries what JavaScript threw;
/// read it with `gild/js_error`, for example `js_error.message(reason)`.
pub type BodyError {
  /// The body couldn't be read, for example because it was already read or
  /// the connection closed part way through.
  ReadError(reason: JsError)
  /// The body isn't valid JSON.
  InvalidJson(reason: JsError)
}

/// Read a body as text.
pub async fn text(body: Body) -> Result(String, BodyError) {
  promise.try_js(fn() { read_text(body) }).await
  |> result.map_error(ReadError)
}

/// Read a body as bytes.
pub async fn bits(body: Body) -> Result(BitArray, BodyError) {
  promise.try_js(fn() { read_bytes(body) }).await
  |> result.map_error(ReadError)
}

/// Read a body as JSON. Decode the result with `gleam/dynamic/decode`.
pub async fn json(body: Body) -> Result(Dynamic, BodyError) {
  let text = text(body).await?
  parse_json(text) |> result.map_error(InvalidJson)
}

@external(javascript, "./body_ffi.mjs", "read_text")
fn read_text(body: Body) -> JsPromise(String)

@external(javascript, "./body_ffi.mjs", "read_bytes")
fn read_bytes(body: Body) -> JsPromise(BitArray)

@external(javascript, "./body_ffi.mjs", "parse_json")
fn parse_json(text: String) -> Result(Dynamic, JsError)
