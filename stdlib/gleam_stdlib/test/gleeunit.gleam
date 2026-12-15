// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2018 The Gleam contributors

/// Find and run all test functions for the current project.
///
/// Any Gleam function in the `test` directory with a name ending in `_test` is
/// considered a test function and will be run.
///
/// A test that panics is considered a failure.
///
pub fn main() -> Nil {
  do_main()
}

@external(javascript, "./gleeunit_ffi.mjs", "main")
fn do_main() -> Nil
