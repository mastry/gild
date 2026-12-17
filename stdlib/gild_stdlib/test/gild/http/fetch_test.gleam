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
  let port = start_server().await
  let assert Ok(request) =
    request.to("http://127.0.0.1:" <> int.to_string(port) <> path)
  request
}

pub async fn send_and_read_text_test() -> Nil {
  let request = request("/text").await
  let assert Ok(response) = fetch.send(request).await
  assert response.status == 200
  assert response.get_header(response, "content-type") == Ok("text/plain")
  let assert Ok(response) = fetch.text(response).await
  assert response.body == "hello"
}

pub async fn non_success_status_is_ok_test() -> Nil {
  let request = request("/missing").await
  let assert Ok(response) = fetch.send(request).await
  assert response.status == 404
}

pub async fn post_with_body_and_header_test() -> Nil {
  let request =
    request("/echo").await
    |> request.set_method(http.Post)
    |> request.set_header("x-wibble", "wobble")
    |> request.set_body("ping")
  let assert Ok(response) = fetch.send(request).await
  assert response.status == 201
  assert list.key_find(response.headers, "x-method") == Ok("POST")
  assert list.key_find(response.headers, "x-wibble") == Ok("wobble")
  let assert Ok(response) = fetch.text(response).await
  assert response.body == "ping"
}

pub async fn send_bits_and_read_bits_test() -> Nil {
  let request =
    request("/echo").await
    |> request.set_method(http.Put)
    |> request.set_body(<<1, 2, 3>>)
  let assert Ok(response) = fetch.send_bits(request).await
  let assert Ok(response) = fetch.bits(response).await
  assert response.body == <<1, 2, 3>>
}

pub async fn read_bits_test() -> Nil {
  let request = request("/bytes").await
  let assert Ok(response) = fetch.send(request).await
  let assert Ok(response) = fetch.bits(response).await
  assert response.body == <<0, 1, 2, 255>>
}

pub async fn read_json_test() -> Nil {
  let request = request("/json").await
  let assert Ok(response) = fetch.send(request).await
  let assert Ok(response) = fetch.json(response).await
  let decoder = {
    use name <- decode.field("name", decode.string)
    use n <- decode.field("n", decode.int)
    decode.success(#(name, n))
  }
  assert decode.run(response.body, decoder) == Ok(#("gild", 1))
}

pub async fn invalid_json_test() -> Nil {
  let request = request("/bad-json").await
  let assert Ok(response) = fetch.send(request).await
  let assert Error(fetch.BodyError(body.InvalidJson(reason))) =
    fetch.json(response).await
  assert js_error.name(reason) == "SyntaxError"
  Nil
}

pub async fn body_read_twice_test() -> Nil {
  let request = request("/text").await
  let assert Ok(response) = fetch.send(request).await
  let assert Ok(_) = fetch.text(response).await
  let assert Error(fetch.BodyError(body.ReadError(_))) =
    fetch.text(response).await
  Nil
}

pub async fn connection_refused_test() -> Nil {
  let assert Ok(request) = request.to("http://127.0.0.1:1/")
  let assert Error(fetch.NetworkError(_)) = fetch.send(request).await
  Nil
}

pub async fn get_with_body_is_network_error_test() -> Nil {
  let request = request("/echo").await |> request.set_body("not allowed")
  let assert Error(fetch.NetworkError(_)) = fetch.send(request).await
  Nil
}

// `?` chains the steps, as a caller would.
async fn fetch_text(path: String) -> Result(String, fetch.FetchError) {
  let request = request(path).await
  let response = fetch.send(request).await?
  let response = fetch.text(response).await?
  Ok(response.body)
}

pub async fn question_mark_chain_test() -> Nil {
  assert fetch_text("/text").await == Ok("hello")
}
