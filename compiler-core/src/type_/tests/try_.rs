// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The rscript contributors

//! Type checking `?` isn't implemented yet, so it is rejected with a clear
//! error. Replaced by real tests when `?` is type checked (phase 6b).

use crate::assert_js_module_error;

#[test]
fn try_is_not_supported_yet() {
    assert_js_module_error!("pub fn main(x) { x? }");
}
