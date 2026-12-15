<!--
SPDX-License-Identifier: Apache-2.0
SPDX-FileCopyrightText: 2026 The rscript contributors
-->

# stdlib

Packages bundled with the compiler.

| Package            | Upstream                                   | Version | Commit    |
| ------------------ | ------------------------------------------ | ------- | --------- |
| `gleam_stdlib`     | https://github.com/gleam-lang/stdlib       | 1.3.2   | `38bd7a1` |
| `gleam_javascript` | https://github.com/gleam-lang/javascript   | 1.0.1   | `b51b436` |
| `gleam_http`       | https://github.com/gleam-lang/http         | 4.5.0   | `b3fe41d` |
| `splitter`         | https://github.com/lpil/splitter           | 1.3.0   | `2d9aa93` |
| `rscript_stdlib`   | (this repository)                          | 0.1.0   |           |

`rscript_stdlib` has `rscript/promise` (`from_js`, for promises from JavaScript)
and `rscript/fetch` (HTTP requests with `fetch`, using `gleam_http`'s types).

The upstream packages are Apache-2.0 licensed; their licence files are kept.
`gleam_javascript` and `splitter` have no licence file upstream, so a copy of
the Apache-2.0 text was added. `splitter` is a dependency of `gleam_http`.

Changes from upstream:

- `.erl` files removed.
- `@external(erlang, ...)` annotations and `@target(erlang)` items removed;
  `@target(javascript)` annotations dropped.
- Gleam bodies of functions that have a JavaScript external removed, since
  they are only used on Erlang. Private items left unused by this were deleted.
- `gleam.toml`: `gleam` version constraint, repository and links removed;
  `target = "javascript"` added.
- `gleam_stdlib/test/gleeunit.gleam` reduced to the JavaScript runner.
- SPDX licence headers added, dated with each upstream repository's first year.

Run each package's tests with `gleam test` in its directory.
