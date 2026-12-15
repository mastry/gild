<!--
SPDX-License-Identifier: Apache-2.0
SPDX-FileCopyrightText: 2026 The rscript contributors
-->

# stdlib

Packages bundled with the compiler. When a project or any of its dependencies
requires one of them, the build uses the bundled copy instead of the Hex one.
A Hex version requirement on a bundled package must accept the bundled version.

| Package            | Upstream                                 | Version | Commit    |
| ------------------ | ---------------------------------------- | ------- | --------- |
| `gleam_javascript` | https://github.com/gleam-lang/javascript | 1.0.1   | `b51b436` |
| `rscript_stdlib`   | (this repository)                        | 0.2.0   |           |

Only packages the compiler needs changed are bundled. `gleam_stdlib` and
`gleam_http` come from Hex.

`rscript_stdlib` has `rscript/promise` (`from_js`, for promises from JavaScript),
`rscript/js_error` (the `JsError` type for values JavaScript throws or rejects
with, and `try` for catching throws) and `rscript/fetch` (HTTP requests with
`fetch`, using `gleam_http`'s types).

`gleam_javascript` is Apache-2.0 licensed. It has no licence file upstream, so
a copy of the Apache-2.0 text was added. Changes from upstream:

- `gleam/javascript/promise.Promise` is an alias for the built-in `Promise`,
  so `await` accepts promises from packages built on `gleam_javascript`. The
  FFI uses the prelude's `PromiseLayer` instead of its own copy.
- `gleam.toml`: `gleam` version constraint, repository and links removed;
  `target = "javascript"` added.
- SPDX licence headers added, dated with the upstream repository's first year.
- `test/gleam/javascript/async_test.gleam` added.

Run each package's tests with `gleam test` in its directory.
