<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2023 The Gleam contributors
-->

# Annoyances

This document lists issues and annoyances with writing Gild code today that
don't have an agreed solution yet, so that we can devise solutions to them in
future. Some are inherited from Gleam.

## Bundling compiled JavaScript is non-obvious

There is no bundle command. You have to know where the compiled modules are, and
that the entry module exports `main` without calling it, so bundling that module
directly gives a program that does nothing. `gild run` avoids this by writing a
file that calls `main`.

The README describes how to bundle by hand. A `gild export` target that writes
the entrypoint could remove the manual step.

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
