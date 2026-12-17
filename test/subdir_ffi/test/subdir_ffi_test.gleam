// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2021 The Gleam contributors

import gleam/option.{Some}
import nested/submodule
import project

pub fn main() {
  project.main()
  let assert Ok(1) = submodule.ok_one()
  let assert Some("x") = submodule.some_x()
  let assert "plain" = submodule.plain()
  let assert "hello from #app" = submodule.app_greeting()
}
