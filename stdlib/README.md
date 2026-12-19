<!--
SPDX-License-Identifier: Apache-2.0
SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# stdlib

Packages bundled with the compiler. When a project or any of its dependencies
requires one of them, the build uses the bundled copy instead of the Hex one.
A Hex version requirement on a bundled package must accept the bundled version.

| Package            | Upstream                                 | Version | Commit    |
| ------------------ | ---------------------------------------- | ------- | --------- |
| `gleam_javascript` | https://github.com/gleam-lang/javascript | 1.0.1   | `b51b436` |
| `gleeunit`         | https://github.com/lpil/gleeunit         | 1.11.0  | Hex tarball (checksum `EC31ABA7...E21826`) |
| `gild_stdlib`      | (this repository)                        | 0.7.0   |           |

Only packages the compiler needs changed are bundled. `gleam_stdlib` and
`gleam_http` come from Hex, as does any other Gleam package that supports
JavaScript, such as `gleam_time` or `gleam_regexp`.

`gild_stdlib` has `gild/promise` (`from_js` and `try_js`, for promises from
JavaScript), `gild/js_error` (the `JsError` type for values JavaScript throws
or rejects with, and `try` for catching throws), `gild/uint8_array`
(converting between `BitArray` and `Uint8Array`), `gild/js` (`null`, which
`dynamic.nil()` can't make because it is `undefined`), `gild/http/fetch` (HTTP
requests with `fetch`, using `gleam_http`'s types) and `gild/http/body`
(reading the body of a JavaScript `Request` or `Response`).

`gleam_javascript` is Apache-2.0 licensed. It has no license file upstream, so
a copy of the Apache-2.0 text was added. Changes from upstream:

- `gleam/javascript/promise.Promise` is an alias for the built-in `Promise`,
  so `await` accepts promises from packages built on `gleam_javascript`. The
  FFI uses the prelude's `PromiseLayer` instead of its own copy.
- `gleam.toml`: `gleam` version constraint, repository and links removed;
  `licences` spelled `licenses`; `target = "javascript"` added.
- SPDX license headers added, dated with the upstream repository's first year.
- `test/gleam/javascript/async_test.gleam` added.

`gild_stdlib` uses `gild.toml` as its config file. Its source files keep the
`.gleam` extension, except `test/gild/gild_source_test.gild`, which checks that
the bundled gleeunit finds `.gild` tests. The compiler reads `gild.toml` or
`gleam.toml` in a bundled package.

`gleeunit` is Apache-2.0 licensed. It is the 1.11.0 Hex tarball with these
changes:

- `LICENCE` is renamed to `LICENSE`. Its text is unchanged.
- The Erlang-only files are removed: `src/*.erl`, `src/gleeunit.app.src` and
  `include/`. The Gleam sources are unchanged, so their Erlang `@external`
  annotations remain (the compiler still parses them).
- `gleam.toml`: `repository`, `links` and the `gleam` version constraint
  removed; `licences` spelled `licenses`; `target = "javascript"` added;
  `gild.toml` added to the Deno `allow_read` list; the `testhelper` dev dependency removed.
- `src/gleeunit_ffi.mjs`, so tests in `.gild` files are found and either config
  file is read:
  - `gleamFiles` yields paths ending in `.gild` or `.gleam`
    (`path.endsWith(".gleam")` became
    `path.endsWith(".gild") || path.endsWith(".gleam")`).
  - The JavaScript module path replaces either extension with `.mjs`
    (`.replace(".gleam", ".mjs")` became `.replace(/\.(gild|gleam)$/, ".mjs")`).
  - A new `readProjectConfig()` reads `gild.toml`, then `gleam.toml`, and
    `readRootPackageName` takes the package name from whichever it found. The
    error message names that file. On Deno it first tries the candidates whose
    read permission is already granted (`Deno.permissions.querySync`), so a
    `gleam.toml` project with upstream's `allow_read` list is not prompted for
    `gild.toml`; if neither is granted it uses the order above.
- SPDX license headers added, dated with the upstream repository's first year (2021). `README.md` is otherwise unchanged and still describes `gleam.toml`.

Run each package's tests with `gild test` in its directory.
