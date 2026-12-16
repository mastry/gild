// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gleam contributors

import ffi

pub fn typescript_file_included_test() {
  let path = "./_gild/dev/javascript/language/ffi_typescript.ts"
  assert ffi.file_exists(path)
}
