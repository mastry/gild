// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2022 The Gleam contributors

@external(javascript, "./thing.mjs", "make")
pub fn thing() -> Nil

@external(javascript, "./the_thing.mjs", "make_new")
pub fn escaped_thing() -> Nil
