<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Bit Array Gaps on JavaScript Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Accept `native` endianness and `utf32_codepoint` patterns on the JS target, and add `gild/uint8_array` to gild_stdlib.

**Architecture:** `native` becomes an alias for little-endian at the AST helper (`BitArraySegment::endianness`), so codegen and the pattern compiler pick it up with no further change. `utf32_codepoint` patterns get a fixed 32-bit size in the pattern compiler and a new validity test modelled on `SegmentIsFiniteFloat`. The `Uint8Array` module is plain Gleam + `.mjs` FFI over the prelude `BitArray` class.

**Tech Stack:** Rust (compiler-core), JS prelude (`compiler-core/templates/prelude.mjs`), Gleam/JS (gild_stdlib), insta snapshots.

**Spec:** `docs/superpowers/specs/2026-12-16-bit-array-gaps-design.md`

## Global Constraints

- Branch `bit-arrays-native-utf32`; merge into local `main` only when everything in Task 4 passes. Do not push.
- No change to runtime representation or results of code that compiled before.
- `utf8_codepoint` / `utf16_codepoint` patterns stay rejected on JS.
- Valid codepoint: `0 <= n <= 0x10FFFF` and not `0xD800..=0xDFFF`.
- New source files carry the SPDX header used in gild_stdlib (`Apache-2.0`, `2026 The Gild contributors`).
- Bundled stdlib is embedded at `cargo build` time: rebuild (`cargo build`) after editing `stdlib/` before running anything that depends on it.
- CI builds tests with `RUSTFLAGS="-D warnings"` and runs clippy and rustfmt.

## Review Focus

1. `native` in construction and in module constants (`const x = <<1:16-native>>`), not just patterns: must produce little-endian bytes. Pinned in Task 1.
2. A discarded codepoint (`<<_:utf32_codepoint, _:bits>>`) still rejects invalid values. Pinned in Task 2.
3. Boundary values: `0x10FFFF` matches; `0x110000`, `0xD800`, `0xDFFF` fall through. Pinned in Task 2.
4. `from_bit_array` on a slice that starts mid-byte copies correctly; on a byte-aligned slice it shares memory. Pinned in Task 3.
5. `to_bit_array` of a `Uint8Array` that is a `subarray` view into a larger buffer sees only its own bytes. Pinned in Task 3.

---

### Task 1: `native` endianness

**Files:**
- Modify: `compiler-core/src/ast.rs:3990` (`BitArraySegment::endianness`)
- Modify: `compiler-core/src/bit_array.rs:159-167` (remove JS rejection), `:431-432` (remove `UnsupportedOption::NativeEndianness`)
- Modify: `compiler-core/src/error.rs:4069-4079` (remove the match arm)
- Modify: `compiler-core/src/type_/tests/errors.rs:3371` (delete `native_endianness_javascript_target` and its snapshot)
- Test: `compiler-core/src/javascript/tests/bit_arrays.rs`, `test/language/test/language/bit_array_test.gleam`
- Modify: `CHANGELOG.md` (Unreleased → Compiler)

**Interfaces:**
- Produces: `BitArraySegment::endianness()` returns `Endianness::Little` when the segment has `little` or `native`.

- [ ] **Step 1: Write failing tests**

In `javascript/tests/bit_arrays.rs`, snapshot tests (`assert_js!`):
- `native_endianness_construction`: `pub fn go(x) { <<x:16-native>> }`
- `native_endianness_pattern`: `pub fn go(x) { let assert <<a:16-native>> = x  a }`
- `native_endianness_constant`: `pub const x = <<258:16-native>>`
- `native_and_little_share_read`: a `case` with `<<a:16-native>> -> a` then `<<b:16-little>> -> b`; snapshot must show a single slice read for both.

In `test/language/.../bit_array_test.gleam` (runs on Node, Deno, Bun):
```gleam
pub fn native_endianness_is_little_test() {
  assert <<258:16-native>> == <<2, 1>>
  let assert <<x:16-native>> = <<2, 1>>
  assert x == 258
  assert <<1.5:float-native>> == <<1.5:float-little>>
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p gleam-core native_endianness`
Expected: FAIL with "Unsupported endianness" error.

- [ ] **Step 3: Implement**

`endianness()` matches `Little { .. } | Native { .. }`. Remove the JS rejection, the enum variant and the error arm. Delete the now-obsolete error test and its `.snap` file.

- [ ] **Step 4: Verify**

Run: `cargo test -p gleam-core bit_array` then `cargo insta review` (accept only the four new snapshots), then `cd test/language && make clean nodejs`.
Expected: all pass; snapshots show little-endian (`false` for the is-big argument).

- [ ] **Step 5: Changelog + commit**

CHANGELOG entry: "The `native` endianness option is now supported. JavaScript engines are little-endian, so it is the same as `little`."

```bash
git add -A compiler-core CHANGELOG.md test/language
git commit -m "Support native endianness on JavaScript"
```

---

### Task 2: `utf32_codepoint` patterns

**Files:**
- Modify: `compiler-core/src/bit_array.rs:112` (reject only `Utf8Codepoint | Utf16Codepoint` in patterns)
- Modify: `compiler-core/src/error.rs:4080-4089` (message)
- Modify: `compiler-core/src/exhaustiveness.rs`: `segment_size` (~4118), test generation (~3929), `BitArrayTest` enum (1032) and every exhaustive match over it (283-361, 640, 1070-1120, `equivalent_to` ~1548)
- Modify: `compiler-core/src/javascript/decision.rs`: test codegen (~1575), slice read (~1807)
- Modify: `compiler-core/templates/prelude.mjs` (add `isValidCodepoint`), plus the tracker/import plumbing used for `bit_array_slice_to_int_used`
- Modify: `compiler-core/src/type_/tests/errors.rs:3382-3414` (utf32 test removed; utf8/utf16 snapshots updated)
- Test: `compiler-core/src/javascript/tests/bit_arrays.rs`, `test/language/test/language/bit_array_test.gleam`
- Modify: `CHANGELOG.md`

**Interfaces:**
- Consumes: Task 1's `endianness()`.
- Produces: `BitArrayTest::SegmentIsUtf32Codepoint { read_action: ReadAction }`; prelude export `isValidCodepoint(n: number): boolean`.

- [ ] **Step 1: Write failing tests**

JS snapshots (`assert_js!`): `utf32_codepoint_pattern`, `utf32_codepoint_little_pattern`, `utf32_codepoint_discard_pattern` (`<<_:utf32_codepoint, rest:bits>>`), `utf32_codepoint_then_variable_size` (`<<c:utf32_codepoint, n, data:bytes-size(n)>>`).

Error snapshots stay for `utf8_codepoint_javascript_target` / `utf16_codepoint_javascript_target` with the new message.

Language tests: remove `@target(erlang)` from `pattern_match_utf32_codepoint_little_test`, and add:
```gleam
pub fn pattern_match_utf32_codepoint_big_test() {
  let assert <<c:utf32_codepoint, rest:bits>> = <<"🌍a":utf32>>
  assert c == ffi.utf_codepoint(127_757)
  assert rest == <<"a":utf32>>
}

pub fn pattern_match_utf32_codepoint_boundaries_test() {
  let check = fn(bits) {
    case bits {
      <<_:utf32_codepoint>> -> True
      _ -> False
    }
  }
  assert check(<<0x10FFFF:32>>)
  assert check(<<0:32>>)
  assert !check(<<0x110000:32>>)
  assert !check(<<0xD800:32>>)
  assert !check(<<0xDFFF:32>>)
  assert !check(<<0x41:24>>)
}
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p gleam-core utf32_codepoint`
Expected: FAIL with "UTF-codepoint pattern matching is not supported".

- [ ] **Step 3: Implement**

- Type check: allow `Utf32Codepoint` in patterns. New message: title unchanged; text "The {target} target supports only `utf32_codepoint` in patterns, not `utf8_codepoint` or `utf16_codepoint`."
- `segment_size`: `None if segment.has_utf32_codepoint_option() => ReadSize::ConstantBits(32.into())`, placed before the `match pattern` fallback.
- Test generation: for `type_.is_utf_codepoint()` push `SegmentIsUtf32Codepoint { read_action }` before the `Match` test (same place as `SegmentIsFiniteFloat`, regardless of whether the value is a discard).
- Treat the new variant like `SegmentIsFiniteFloat` in every exhaustive match (refutable, binds nothing, equivalent only to an identical test).
- decision.rs test codegen: `isValidCodepoint(bitArraySliceToInt(value, start, end, isBig, false))`, built the same way as the finite-float branch.
- decision.rs read: `ReadType::UtfCodepoint` → `new UtfCodepoint(bitArraySliceToInt(..., false))`; keep the panic for `ReadType::String`. Mark `UtfCodepoint` as used so the prelude import is emitted.

- [ ] **Step 4: Verify**

Run: `cargo test -p gleam-core` then `cargo insta review` (accept new/changed snapshots after reading them), then `cd test/language && make clean nodejs deno bun`.
Expected: all pass.

- [ ] **Step 5: Changelog + commit**

CHANGELOG: "`utf32_codepoint` segments can now be used in bit array patterns. `utf8_codepoint` and `utf16_codepoint` patterns are still not supported."

```bash
git add -A compiler-core CHANGELOG.md test/language
git commit -m "Support utf32_codepoint bit array patterns"
```

---

### Task 3: `gild/uint8_array`

**Files:**
- Create: `stdlib/gild_stdlib/src/gild/uint8_array.gleam`, `stdlib/gild_stdlib/src/gild/uint8_array_ffi.mjs`
- Create: `stdlib/gild_stdlib/test/gild/uint8_array_test.gleam`, `stdlib/gild_stdlib/test/gild/uint8_array_test_ffi.mjs`
- Modify: `stdlib/gild_stdlib/gild.toml` (version `0.3.0` → `0.4.0`)
- Modify: `CHANGELOG.md`

**Interfaces:**
- Produces:
  ```gleam
  pub type Uint8Array
  pub fn from_bit_array(bits: BitArray) -> Result(Uint8Array, Nil)
  pub fn to_bit_array(array: Uint8Array) -> BitArray
  pub fn copy(array: Uint8Array) -> Uint8Array
  ```

- [ ] **Step 1: Write failing tests**

Test FFI helpers (in `uint8_array_test_ffi.mjs`): `of(List(Int)) -> Uint8Array`, `set(Uint8Array, Int, Int) -> Nil`, `to_list(Uint8Array) -> List(Int)`, `subarray(Uint8Array, Int, Int) -> Uint8Array`.

Tests:
- `round_trip_test`: `to_bit_array(of([1,2,3])) == <<1,2,3>>`; `from_bit_array(<<1,2,3>>) |> result.map(to_list) == Ok([1,2,3])`.
- `not_whole_bytes_test`: `from_bit_array(<<1:3>>) == Error(Nil)`.
- `to_bit_array_shares_memory_test`: `a = of([1,2])`, `b = to_bit_array(a)`, `set(a, 0, 9)`, `b == <<9,2>>`.
- `from_bit_array_shares_memory_test`: `let assert Ok(a) = from_bit_array(bits)`; `set(a, 0, 9)`; `bits == <<9, ...>>`.
- `unaligned_slice_copies_test`: `let assert <<_:4, rest:bytes-size(2), _:4>> = <<0x12, 0x34, 0x56>>`; `from_bit_array(rest) |> result.map(to_list) == Ok([0x23, 0x45])`.
- `subarray_view_test`: `to_bit_array(subarray(of([1,2,3,4]), 1, 3)) == <<2,3>>`.
- `copy_does_not_share_test`: `c = copy(a)`; `set(a, 0, 9)`; `to_list(c)` unchanged.

- [ ] **Step 2: Run to verify failure**

Run: `cargo build && cd stdlib/gild_stdlib && cargo run --manifest-path ../../Cargo.toml --quiet -- test`
Expected: FAIL, module `gild/uint8_array` not found.

- [ ] **Step 3: Implement**

FFI imports `BitArray` from the prelude (as the other gild_stdlib FFI files do). `fromBitArray`: `bitSize % 8 !== 0` → `Error(undefined)`; `bitOffset === 0` → `Ok(bits.rawBuffer)` (the constructor guarantees its length is exact); otherwise `Ok(Uint8Array.from({length: byteSize}, (_, i) => bits.byteAt(i)))`. `toBitArray`: `new BitArray(array)`. `copy`: `array.slice()`.

Module docs state the ownership rule from the spec verbatim: shared memory means writes to the `Uint8Array` from JS after conversion change the `BitArray`; call `copy` first when JS will keep writing to the buffer. Doc on `from_bit_array` notes the copy for bit arrays that don't start on a byte boundary.

- [ ] **Step 4: Verify**

Run the Step 2 command again.
Expected: PASS (all gild_stdlib tests).

- [ ] **Step 5: Changelog + commit**

CHANGELOG: "gild_stdlib 0.4.0 adds `gild/uint8_array` for converting between `BitArray` and JavaScript `Uint8Array` without copying."

```bash
git add -A stdlib/gild_stdlib CHANGELOG.md
git commit -m "Add gild/uint8_array to gild_stdlib"
```

---

### Task 4: Full verification and merge

- [ ] **Step 1:** `cargo fmt --all -- --check` → no output.
- [ ] **Step 2:** `cargo clippy --workspace --all-targets -- -D warnings` → no warnings.
- [ ] **Step 3:** `RUSTFLAGS="-D warnings" cargo test --workspace` → all pass.
- [ ] **Step 4:** `make test` (repo root; includes test/project_javascript, project_path_deps, project_git_deps) → passes.
- [ ] **Step 5:** `gild test` in `stdlib/gleam_javascript` and `stdlib/gild_stdlib`; `make clean nodejs deno bun` in `test/language`; a `gild new` project builds and tests → all pass.
- [ ] **Step 6:** Tick part 1 in `~/rug/JS-SEMANTICS-PLAN.md` Status.
- [ ] **Step 7:** `git switch main && git merge --ff-only bit-arrays-native-utf32`. Do not push.
