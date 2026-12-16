<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gleam contributors
-->

# erlang-consult

A reader for Erlang terms in the `file:consult/1` format.

## Why Gild has it

Gild compiles to JavaScript only, but it still installs packages from Hex. Every
Hex package tarball contains a `metadata.config` file written as Erlang terms,
whatever language the package is written in. This crate parses that file.

`compiler-core/src/hex.rs` uses it to read two fields from each downloaded
package:

- `app`: the package's application name.
- `build_tools`: which build tools the package uses. Gild refuses packages it
  cannot build, such as ones that need `mix` or `rebar3`, with an
  "Unsupported build tool" error.

The "Erlang" in the name refers to the file format, not the Erlang compile
target. Keep this crate for as long as Gild reads packages from Hex.

## Scope

It supports only the subset of term syntax that Hex metadata uses. The header
comment in `src/lib.rs` lists what it does not support.
