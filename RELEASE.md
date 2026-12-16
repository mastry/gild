<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2020 The Gleam contributors
-->

# Release checklist

1. Write release post on website.
2. Update documentation on website (language server, gild.toml, etc).
3. Update the version in each `Cargo.toml`. This is the Gild version.
   `GLEAM_COMPAT_VERSION` in `compiler-core/src/version.rs` changes only when
   Gild matches a newer Gleam release.
4. Run `make test build`. Check that the `gild` binary is built.
5. Git commit, tag, push, push tags.
6. Wait for CI release build to finish.
7. Publish release on GitHub from draft made by CI.
8. Share website release post.
