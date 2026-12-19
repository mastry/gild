<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Benchmarks

| Project | What it measures |
|---|---|
| `list` | Building, walking and slicing lists |
| `repeated_work` | Building a value on each call, compared with building it once |
| `equality` | `==` on custom types, compared with a function for each type |

Run all of them on Node, Deno and Bun with `make benchmark` in the root of the
repository. It takes about 6 minutes. To run one, use `make` in its directory, or
`make nodejs`, `make deno` or `make bun` for one runtime.

Don't run anything else at the same time, including builds and rust-analyzer.

`repeated_work` and `equality` back up two entries in
[`docs/annoyances.md`](../docs/annoyances.md). Before timing anything, they check
that all the ways of doing the same work give the same answers.

## Results

Measured on 2026-12-19 in the development container (arm64 Linux, 7 CPUs, model
not reported), with Node 25.9.0, Deno 2.2.15, Bun 1.2.23 and `gleam_stdlib` 1.3.2.

The figures are nanoseconds per call: the middle of the medians from three runs,
including a few nanoseconds for the loop.

### Repeated work

| Case | Variant | Node | Deno | Bun |
|---|---|---|---|---|
| Table, 10 entries | Dict rebuilt on each call | 374 | 415 | 415 |
| | List scan | 581 | 605 | 288 |
| | `case` | 26 | 28 | 14 |
| | Dict built at load | 80 | 82 | 47 |
| | Dict built lazily | 80 | 84 | 50 |
| Table, 100 entries | Dict rebuilt on each call | 5,813 | 6,867 | 6,651 |
| | List scan | 4,826 | 5,036 | 2,459 |
| | `case` | 158 | 160 | 88 |
| | Dict built at load | 83 | 84 | 51 |
| | Dict built lazily | 83 | 85 | 52 |
| Table, 1,000 entries | Dict rebuilt on each call | 71,625 | 80,063 | 81,281 |
| | List scan | 46,802 | 48,333 | 24,437 |
| | Dict built at load | 86 | 90 | 56 |
| | Dict built lazily | 88 | 91 | 58 |
| Regex, `[0-9]+` | Created on each call | 63 | 71 | 37 |
| | Built at load | 23 | 24 | 16 |
| | Built lazily | 23 | 24 | 17 |
| Regex, email address | Created on each call | 104 | 115 | 43 |
| | Built at load | 31 | 33 | 25 |
| | Built lazily | 32 | 34 | 25 |
| `Intl.NumberFormat` | Created on each call | 11,596 | 13,622 | 12,577 |
| | Built at load | 228 | 253 | 129 |
| | Built lazily | 228 | 255 | 128 |

- Building once is 5 to 9 times faster for a table of 10 entries, and at least 70
  times faster for 100.
- It is 51 to 98 times faster for `Intl.NumberFormat`.
- It is only 2 to 3 times faster for a regex. This is a plain `RegExp`. A library
  may do more work for each regex.
- Reading a lazy value costs about the same as reading one built at load.
- `case` is the fastest choice for 10 entries, but slower than a prebuilt dict
  for 100. Scanning a list is always much slower than a prebuilt dict.

### Equality

These compare values that are equal but not the same object.

| Shape | Variant | Node | Deno | Bun |
|---|---|---|---|---|
| Two fields | `==` | 245 | 259 | 153 |
| | `==` with shortcut | 91 | 96 | 182 |
| | By hand | 11 | 11 | 8 |
| Twelve fields | `==` | 468 | 531 | 349 |
| | `==` with shortcut | 279 | 291 | 276 |
| | By hand | 41 | 42 | 32 |
| Nested four deep | `==` | 852 | 951 | 637 |
| | `==` with shortcut | 309 | 294 | 596 |
| | By hand | 13 | 13 | 14 |
| Several variants | `==` | 249 | 276 | 190 |
| | `==` with shortcut | 97 | 101 | 199 |
| | By hand | 25 | 25 | 18 |
| List of 100 records | `==` | 41,911 | 46,526 | 33,396 |
| | `==` with shortcut | 8,025 | 9,815 | 23,344 |
| | By hand | 700 | 702 | 344 |

"By hand" is a function for the type, like one that the compiler could generate.
"With shortcut" is a copy of `isEqual` that skips the checks for dates, maps and
other JavaScript objects when it has a list or a custom type.

- A function for each type is 10 to 97 times faster here. When both values are the
  same object, the gain is at most about 3 times.
- The shortcut is 1.7 to 5.2 times faster on Node and Deno. On Bun it ranges from
  19% slower to 1.4 times faster. Another way of writing it may do better.
- If only the first of 100 records differs, `==` takes as long as it does for
  equal lists, because it compares from the end. The shortcut takes 161 ns on Node
  and Deno and 320 ns on Bun, and the handwritten function 15 to 17 ns.

### How stable the results are

In 258 of the 285 results, the medians of the three runs were within 10% of each
other. Two things explain most of the rest:

- **Garbage collection.** The shortcut allocates arrays of keys. Changing the size
  of V8's space for new objects moved its medians by up to about 20%, but hardly
  changed its fastest times.
- **One slower run.** A few results on Deno and Bun were slower in one run,
  including their fastest times, by up to 45%. The engine may have optimized the
  code differently. This wasn't confirmed.

Don't read anything into differences of less than about 1.5 times.
