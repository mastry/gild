// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

import gleam/option.{type Option}

pub fn submodule_main() {
  parent_println(message())
  parent_println(elixir_message())
}

@external(erlang, "project_ffi", "log")
@external(javascript, "../project_ffi.mjs", "log")
fn parent_println(a: String) -> Nil

@external(erlang, "submodule_ffi", "main")
@external(javascript, "./submodule_ffi.mjs", "main")
fn message() -> String

@external(erlang, "Elixir.ElixirFile", "main")
@external(javascript, "./submodule_ffi.mjs", "main")
fn elixir_message() -> String

@external(javascript, "./submodule_ffi.mjs", "ok_one")
pub fn ok_one() -> Result(Int, Nil)

@external(javascript, "./submodule_ffi.mjs", "some_x")
pub fn some_x() -> Option(String)

@external(javascript, "./plain_ffi.js", "plain")
pub fn plain() -> String

@external(javascript, "./submodule_ffi.mjs", "app_greeting")
pub fn app_greeting() -> String
