// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2018 The Gleam contributors

import gleeunit

pub fn main() -> Nil {
  gleeunit.main()
}

pub type Target {
  Erlang
  JavaScript
}

pub const current_target = JavaScript
