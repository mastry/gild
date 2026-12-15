//// Make HTTP requests with the JavaScript `fetch` function.
////
//// ```gleam
//// import gleam/http/request
//// import rscript/fetch
////
//// pub async fn get_greeting() -> Result(String, fetch.FetchError) {
////   let assert Ok(request) = request.to("https://example.com/greeting")
////   let response = await fetch.send(request)?
////   let response = await fetch.text(response)?
////   Ok(response.body)
//// }
//// ```

// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

import gleam/dynamic.{type Dynamic}
import gleam/http
import gleam/http/request.{type Request}
import gleam/http/response.{type Response, Response}
import gleam/result
import gleam/uri
import rscript/js_error.{type JsError}
import rscript/promise

/// The body of a response that hasn't been read yet. Read it with `text`,
/// `bits` or `json`. A body can only be read once.
pub type Body

/// Why a request failed. Each variant carries what JavaScript threw; read it
/// with `rscript/js_error`, for example `js_error.message(reason)`.
pub type FetchError {
  /// The request couldn't be sent or no response came back: the network
  /// failed, the server refused the connection, or the request was invalid
  /// (for example a `GET` with a body).
  NetworkError(reason: JsError)
  /// The body couldn't be read, for example because it was already read or
  /// the connection closed part way through.
  BodyError(reason: JsError)
  /// The body isn't valid JSON.
  InvalidJson(reason: JsError)
}

/// Send a request with a text body. An empty body is not sent, so `GET` and
/// `HEAD` requests work with the `""` body that `request.new` gives them.
///
/// A response with any status, including 404 or 500, is `Ok`: check
/// `response.status` to tell them apart.
pub async fn send(
  request: Request(String),
) -> Result(Response(Body), FetchError) {
  await send_raw(request, to_body_init(request.body), request.body != "")
}

/// Send a request with a binary body. An empty body is not sent.
pub async fn send_bits(
  request: Request(BitArray),
) -> Result(Response(Body), FetchError) {
  await send_raw(request, bits_to_bytes(request.body), request.body != <<>>)
}

/// Read a response's body as text.
pub async fn text(
  response: Response(Body),
) -> Result(Response(String), FetchError) {
  let body =
    await promise.from_js(read_text(response.body))
    |> result.map_error(BodyError)
  Ok(response.set_body(response, body?))
}

/// Read a response's body as bytes.
pub async fn bits(
  response: Response(Body),
) -> Result(Response(BitArray), FetchError) {
  let body =
    await promise.from_js(read_bytes(response.body))
    |> result.map_error(BodyError)
  Ok(response.set_body(response, body?))
}

/// Read a response's body as JSON. Decode the result with
/// `gleam/dynamic/decode`.
pub async fn json(
  response: Response(Body),
) -> Result(Response(Dynamic), FetchError) {
  let response = await text(response)?
  let body = parse_json(response.body) |> result.map_error(InvalidJson)
  Ok(response.set_body(response, body?))
}

async fn send_raw(
  request: Request(a),
  body: BodyInit,
  has_body: Bool,
) -> Result(Response(Body), FetchError) {
  let url = request.to_uri(request) |> uri.to_string
  let method = http.method_to_string(request.method)
  let raw =
    await promise.from_js(fetch_raw(
      url,
      method,
      request.headers,
      body,
      has_body,
    ))
    |> result.map_error(NetworkError)
  let raw = raw?
  Ok(Response(status: status(raw), headers: headers(raw), body: raw))
}

/// A value JavaScript's `fetch` accepts as a request body.
type BodyInit

@external(javascript, "./fetch_ffi.mjs", "identity")
fn to_body_init(body: String) -> BodyInit

@external(javascript, "./fetch_ffi.mjs", "bits_to_bytes")
fn bits_to_bytes(bits: BitArray) -> BodyInit

@external(javascript, "./fetch_ffi.mjs", "fetch_raw")
fn fetch_raw(
  url: String,
  method: String,
  headers: List(#(String, String)),
  body: BodyInit,
  has_body: Bool,
) -> JsPromise(Body)

@external(javascript, "./fetch_ffi.mjs", "status")
fn status(response: Body) -> Int

@external(javascript, "./fetch_ffi.mjs", "headers")
fn headers(response: Body) -> List(#(String, String))

@external(javascript, "./fetch_ffi.mjs", "read_text")
fn read_text(response: Body) -> JsPromise(String)

@external(javascript, "./fetch_ffi.mjs", "read_bytes")
fn read_bytes(response: Body) -> JsPromise(BitArray)

@external(javascript, "./fetch_ffi.mjs", "parse_json")
fn parse_json(text: String) -> Result(Dynamic, JsError)
