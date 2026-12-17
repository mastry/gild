// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

import gild/http/body
import gild/http/fetch
import gild/js_error
import gleam/dynamic/decode
import gleam/http
import gleam/http/request.{type Request}
import gleam/http/response
import gleam/int
import gleam/list

@external(javascript, "./fetch_test_ffi.mjs", "start_server")
fn start_server() -> Promise(Int)

async fn request(path: String) -> Request(String) {
  let port = await start_server()
  let assert Ok(request) =
    request.to("http://127.0.0.1:" <> int.to_string(port) <> path)
  request
}

pub async fn send_and_read_text_test() -> Nil {
  let request = await request("/text")
  let assert Ok(response) = await fetch.send(request)
  assert response.status == 200
  assert response.get_header(response, "content-type") == Ok("text/plain")
  let assert Ok(response) = await fetch.text(response)
  assert response.body == "hello"
}

pub async fn non_success_status_is_ok_test() -> Nil {
  let request = await request("/missing")
  let assert Ok(response) = await fetch.send(request)
  assert response.status == 404
}

pub async fn post_with_body_and_header_test() -> Nil {
  let request =
    await request("/echo")
    |> request.set_method(http.Post)
    |> request.set_header("x-wibble", "wobble")
    |> request.set_body("ping")
  let assert Ok(response) = await fetch.send(request)
  assert response.status == 201
  assert list.key_find(response.headers, "x-method") == Ok("POST")
  assert list.key_find(response.headers, "x-wibble") == Ok("wobble")
  let assert Ok(response) = await fetch.text(response)
  assert response.body == "ping"
}

pub async fn send_bits_and_read_bits_test() -> Nil {
  let request =
    await request("/echo")
    |> request.set_method(http.Put)
    |> request.set_body(<<1, 2, 3>>)
  let assert Ok(response) = await fetch.send_bits(request)
  let assert Ok(response) = await fetch.bits(response)
  assert response.body == <<1, 2, 3>>
}

pub async fn read_bits_test() -> Nil {
  let request = await request("/bytes")
  let assert Ok(response) = await fetch.send(request)
  let assert Ok(response) = await fetch.bits(response)
  assert response.body == <<0, 1, 2, 255>>
}

pub async fn read_json_test() -> Nil {
  let request = await request("/json")
  let assert Ok(response) = await fetch.send(request)
  let assert Ok(response) = await fetch.json(response)
  let decoder = {
    use name <- decode.field("name", decode.string)
    use n <- decode.field("n", decode.int)
    decode.success(#(name, n))
  }
  assert decode.run(response.body, decoder) == Ok(#("gild", 1))
}

pub async fn invalid_json_test() -> Nil {
  let request = await request("/bad-json")
  let assert Ok(response) = await fetch.send(request)
  let assert Error(fetch.BodyError(body.InvalidJson(reason))) =
    await fetch.json(response)
  assert js_error.name(reason) == "SyntaxError"
  Nil
}

pub async fn body_read_twice_test() -> Nil {
  let request = await request("/text")
  let assert Ok(response) = await fetch.send(request)
  let assert Ok(_) = await fetch.text(response)
  let assert Error(fetch.BodyError(body.ReadError(_))) =
    await fetch.text(response)
  Nil
}

pub async fn connection_refused_test() -> Nil {
  let assert Ok(request) = request.to("http://127.0.0.1:1/")
  let assert Error(fetch.NetworkError(_)) = await fetch.send(request)
  Nil
}

pub async fn get_with_body_is_network_error_test() -> Nil {
  let request = await request("/echo") |> request.set_body("not allowed")
  let assert Error(fetch.NetworkError(_)) = await fetch.send(request)
  Nil
}

// `?` chains the steps, as a caller would.
async fn fetch_text(path: String) -> Result(String, fetch.FetchError) {
  let request = await request(path)
  let response = await fetch.send(request)?
  let response = await fetch.text(response)?
  Ok(response.body)
}

pub async fn question_mark_chain_test() -> Nil {
  assert await fetch_text("/text") == Ok("hello")
}
