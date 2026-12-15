<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2020 The Gleam contributors
-->

# rscript

A statically typed functional language that compiles to JavaScript.

**Status:** early development. Not ready for use.

## Building

Requires a stable Rust toolchain and Node.js.

```sh
cargo build
cargo test --workspace
```

The compiler binary is at `target/debug/gleam`. It will be renamed later.

## Credits

This project started as a fork of the [Gleam](https://github.com/gleam-lang/gleam)
compiler and is licensed under the Apache License 2.0. See [LICENCE](LICENCE).
