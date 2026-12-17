<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2020 The Gleam contributors
-->

# Gild

A statically typed functional language that compiles to JavaScript.

Gild is a JavaScript-only fork of [Gleam](https://github.com/gleam-lang/gleam)
with `async`/`await` and the `?` operator. It reads Gleam packages from Hex, so
existing Gleam libraries work as dependencies.

**Status:** early development. Not ready for use.

- The binary is `gild`. Source files are `.gild` and the project file is
  `gild.toml`.
- `.gleam` files and `gleam.toml` are still read, in the root package and in
  dependencies. A directory with both `gild.toml` and `gleam.toml` is an error,
  and so is a module defined by both `x.gild` and `x.gleam`.
- Gild has its own version. A package's `gleam = "..."` requirement is checked
  against the Gleam release Gild matches, 1.19.2.
- Publishing to Hex is disabled. Packages that use `async`, `await`, `?` or
  `.gild` files would break for Gleam users.
- Tests run with the bundled gleeunit, which finds `.gild` and `.gleam` test
  files.
- Deno projects with a `gild.toml` that restrict reads must include `gild.toml`
  in `javascript.deno.allow_read`, because gleeunit reads it. Projects with a
  `gleam.toml` keep `gleam.toml` there.

```sh
gild new my_project
cd my_project
gild run
gild test
```

## Packages

Gleam packages from Hex that support JavaScript work with Gild. Add them with
`gild add`, as in Gleam. For example, `gleam_time` gives a clock, calendar dates
and RFC 3339 timestamps, and `gleam_regexp` gives regular expressions.

Only `gleam_javascript`, `gild_stdlib` and `gleeunit` are bundled with the
compiler (see [stdlib/README.md](stdlib/README.md)). Everything else, including
`gleam_stdlib`, comes from Hex.

Packages that don't work:

- Erlang and Elixir packages. Gild builds only Gleam code.
- Functions with only an Erlang implementation, as in Gleam on JavaScript. A
  package such as `gleam_otp` compiles, but calling one of these functions is an
  "Unsupported target" error.
- Packages that need a version of `gleam_javascript` other than the bundled
  one. Dependency resolution fails with a hint that the package is bundled.
- Packages that need a newer Gleam than 1.19.2, or use syntax added to Gleam
  after it.

A package can also depend on a JavaScript runtime. For example, one that uses
Node's `fs` doesn't run in a browser or a Cloudflare Worker.

## Building

Requires a stable Rust toolchain and Node.js.

```sh
cargo build
cargo test --workspace
```

The compiler binary is at `target/debug/gild`.

## Credits

Gild started as a fork of the [Gleam](https://github.com/gleam-lang/gleam)
compiler, created by Louis Pilfold and the Gleam contributors, and is licensed
under the Apache License 2.0. See [LICENCE](LICENCE).
