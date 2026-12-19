<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2023 The Gleam contributors
-->

# Annoyances

This document lists issues and annoyances with writing Gild code today that
don't have an agreed solution yet, so that we can devise solutions to them in
future. Some are inherited from Gleam.

## Only one entrypoint gets a launcher

`gild build` writes a launcher for the package's `main` function. A project
with several entrypoints, such as a browser client and a server, gets only that
one. The others need JavaScript files written by hand.

## Cannot shift repeated work to compile or initialise time

For example, building a lookup table. Constants can't call functions, so
`const codes = dict.from_list([#("GB", 44)])` is a syntax error, and the work is
repeated on each call unless the result is passed around. `Intl` formatters and
regexes have the same problem.

[Benchmarks](../benchmark/README.md#repeated-work) show that building once is at
least 70 times faster for a dict with 100 entries, and at least 50 times faster
for `Intl.NumberFormat`. For a plain JavaScript regex it is only 2 to 3 times
faster. A `case` function is a good substitute for a small table.

JavaScript modules can run code when they load, which Gild could use. A design
has to consider side effects, import cycles and tree shaking. Building a value on
first use instead is about as fast to read.

## JavaScript custom type representation could be faster

Variants without fields are shared constants. Variants with fields are classes
that extend `CustomType`, and `==` on them calls the prelude's generic
`isEqual`, which does a series of type checks and then loops over the object's
keys.

Generating an equality function for each type could make comparing equal values
10 or more times faster, according to
[benchmarks](../benchmark/README.md#equality) of handwritten ones. A shortcut for
custom types in `isEqual` is a smaller change, but the version tried was only 1.7
to 5.2 times faster on Node and Deno, and no faster on Bun for some types. The
effect on bundle size hasn't been measured. Any other change to the
representation needs benchmarks too.
