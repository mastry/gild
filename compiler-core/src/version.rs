// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2022 The Gleam contributors

/// The current version of the Gild compiler. If this does not match what is
/// already in the build folder we will not reuse any cached artefacts and
/// instead build from scratch
pub const GILD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The Gleam release that Gild matches. A package's `gleam = "..."`
/// requirement is checked against this, not against `GILD_VERSION`.
pub const GLEAM_COMPAT_VERSION: &str = "1.19.2";
