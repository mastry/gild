<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Bit array gaps on JavaScript: design

Approved 2026-12-16. Part 1 of the JS-specific semantics plan
(`../../../../JS-SEMANTICS-PLAN.md`, i.e. `~/rug/JS-SEMANTICS-PLAN.md`).

## Intent

Gild targets JavaScript only. Gleam left some bit array syntax unsupported on JS
because the Erlang target covered it. Close the cheap gaps, and give JS interop a
cheap way to move bytes between `BitArray` and `Uint8Array`.

## Goals

1. Accept `native` endianness on JS, in expressions and patterns.
2. Accept `utf32_codepoint` segments in patterns on JS.
3. Add `gild/uint8_array` to gild_stdlib for `BitArray` <-> `Uint8Array`
   conversion.

## Non-goals

- `utf8_codepoint` / `utf16_codepoint` patterns. They are variable-width and
  would need a new size kind in the decision tree. Tabled indefinitely.
- `ArrayBuffer` or other typed array types.
- Mutation APIs for `Uint8Array`.

## Constraint

Compatibility rule from the plan: no change to the runtime representation or
results of existing code. Everything here only makes previously rejected code
compile, or adds a new module.

## Approaches

- `native` endianness: assume little-endian (chosen) vs detect at load time.
  Every JS engine Gild realistically targets is little-endian; detection adds
  runtime branches for no practical gain.
- Uint8Array conversion: zero-copy only, always copy, or zero-copy plus an
  explicit `copy` (chosen). Zero-copy keeps conversion of large buffers free;
  `copy` gives FFI authors a safe option when JS will keep writing to a buffer.

## Design

### `native` endianness

- Remove the JS rejection in `compiler-core/src/bit_array.rs` and the
  `UnsupportedOption::NativeEndianness` variant and its error text.
- `BitArraySegment::endianness()` currently returns `Big` for `native` (an
  Erlang-era default); make it return `Little`. Codegen and the pattern compiler
  both use it, so `<<x:native>>` and `<<x:little>>` in one `case` share a read.

### `utf32_codepoint` in patterns

- The type checker still rejects `utf8_codepoint` / `utf16_codepoint` patterns
  on JS; its message says only `utf32` codepoint patterns are supported.
- Pattern compiler: the segment has a constant size of 32 bits.
- JS codegen: read 32 bits as an unsigned int with the segment's endianness;
  the segment matches only if the value is a valid codepoint (`<= 0x10FFFF` and
  not in `0xD800..=0xDFFF`). The bound value is `new UtfCodepoint(n)`, the same
  runtime class construction uses.
- Tests: match, invalid values falling through to the next clause, big and
  little endian, followed by `rest:bits`, exhaustiveness, and error snapshots for
  utf8/utf16.

### `gild/uint8_array`

```gleam
pub type Uint8Array

/// Error if the bit array is not a whole number of bytes. Shares memory when
/// the bits start on a byte boundary; copies otherwise.
pub fn from_bit_array(bits: BitArray) -> Result(Uint8Array, Nil)

/// Shares memory with the given array.
pub fn to_bit_array(array: Uint8Array) -> BitArray

/// A new array with its own memory.
pub fn copy(array: Uint8Array) -> Uint8Array
```

Ownership rule, in the module docs: shared memory means writes to the
`Uint8Array` from JS after conversion change the `BitArray`; call `copy` first
when JS will keep writing to the buffer.

## Left to the builder

- Exact error wording, test module names, the gild_stdlib version bump.
- Whether `byte_size`/`length` helpers are worth adding to the module (keep
  small unless needed by tests).

## Process

Branch `bit-arrays-native-utf32`; merge into local `main` when the full suite
(including the CI-only checks listed in the project memory) passes.
