<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gleam contributors
-->

# license_bundler

A small program that creates a `gild-licenses.html` which details all the
licenses of the Rust code used in the Gild project. It is written in Gild and
needs `cargo` on the `PATH`. Nothing runs it automatically, so run it from this
directory with a Gild you have built:

```sh
../target/debug/gild run
```
