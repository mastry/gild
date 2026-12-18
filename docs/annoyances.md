<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2023 The Gleam contributors
-->

# Annoyances

This document lists issues and annoyances with writing Gild code today that
don't have an agreed solution yet, so that we can devise solutions to them in
future. Some are inherited from Gleam.

## Bundling compiled JavaScript is non-obvious

`gild build` writes a launcher for the package's `main` function, which can be
given to a bundler. These are still awkward:

- A project with several entrypoints, such as a browser client and a server, gets
  one launcher. The others need JavaScript files written by hand.
- A Cloudflare Worker exports handlers instead of calling `main`, so it also
  needs a JavaScript file written by hand.
- Getting a single file needs a separate bundler.

## Cannot shift repeated work to compile or initialise time

For example, regex compilation. Constants can't call functions, so
`const pattern = compile("[0-9]+")` is a syntax error, and the work is repeated
on each call unless the result is passed around.

JavaScript modules can run code when they load, which Gild could use. A design
has to consider side effects, import cycles and tree shaking.

## JavaScript custom type representation could be faster

Variants without fields are shared constants. Variants with fields are classes
that extend `CustomType`, and `==` on them calls the prelude's generic
`isEqual`, which does a series of type checks and then loops over the object's
keys.

Generating an equality function for each type may be faster. This needs
benchmarks, and so does any other change to the representation.
