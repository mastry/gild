<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Annoyance Benchmarks Implementation Plan

**Goal:** Measure two items in `docs/annoyances.md`, so that decisions about them rest on numbers: repeated work that can't move to initialise time, and the cost of `==` on custom types.

**Architecture:** Two new projects beside `benchmark/list`, both using `gleamy_bench`. Handwritten code stands in for what the compiler might generate one day, so neither needs a compiler change.

**Tech Stack:** Gild, a little JavaScript FFI, `gleamy_bench` 0.6, on Node, Deno and Bun.

## What each benchmark answers

| Project | Question | Result that would support a change |
|---|---|---|
| `benchmark/repeated_work` | How much does rebuilding a value on each call cost, compared with building it once? | Building once is at least 10 times faster for common cases, and the workarounds are clearly slower too |
| `benchmark/repeated_work` | Does a lazy value cost more to read than one built at load? | If the difference is within noise, read speed is no argument against lazy |
| `benchmark/equality` | How much faster is an equality function per type than the prelude's `isEqual`? | At least twice as fast for most shapes on all three runtimes |

The thresholds are proposals. Agree on them before running the full benchmarks.

## What a prototype showed

Checked on 2026-12-19 in the development container, with short runs (300 ms each). These are rough figures for planning, not results. Times are medians for 1,000 calls, including the loop.

| Case | Node | Deno | Bun |
|---|---|---|---|
| 100-entry dict, rebuilt on each call | 7.17 ms | 7.25 ms | 10.20 ms |
| 100-entry list scan, key in the middle | 3.93 ms | 4.09 ms | 1.64 ms |
| Dict built at load | 0.084 ms | 0.088 ms | 0.057 ms |
| Dict built lazily | 0.084 ms | 0.089 ms | 0.059 ms |
| `==` on equal two-field records | 0.183 ms | 0.317 ms | 0.444 ms |
| Handwritten equality on the same records | 0.005 ms | 0.005 ms | 0.003 ms |

It also found problems that the design has to handle:

- **One call is too fast to time.** `gleamy_bench` reads the clock around every call. The smallest clock step seen was 0.5 µs on Deno and about 0.04 µs on Node and Bun, while a lookup takes well under 0.1 µs. Timing single lookups gave a relative standard deviation in the thousands of percent.
- **The engine may remove work whose result is unused.** The handwritten equality figures are about 5 ns a call or less, and lower than the prototype's empty loop. `bench.repeat` discards results, so this comparison can't be trusted yet.
- **The empty loop wasn't a fair baseline.** It built a new `Error(Nil)` each time.
- **`make benchmark` is broken.** `benchmark/list/Makefile` runs its `erlang` goal first, and `gild` now rejects `--target erlang`.

## Decisions

- **Two projects, not additions to `benchmark/list`.** Each can be run alone, and `list` keeps its old dependency versions.
- **Batch fast operations and use every result.** A local `batch` helper replaces `bench.repeat`. It runs the function a fixed number of times and folds each result into an `Int` that it returns.
- **"Built at load" is a module-level `const` in an FFI file**, and "lazy" is `cache ??= build()` in the same file.
- **Builders live in their own module.** The FFI file imports the builder. If the builder were in the module that imports the FFI file, that would be an import cycle, which is one of the problems a real design must solve.
- **The benchmarks don't run in CI.** Shared runners are too noisy, and no pass or fail limit makes sense yet.

**Not included:** language or compiler changes, derived constants such as `60 * 60 * 24` and run-once state (speed isn't the problem there), bundle size, and startup cost for a whole application.

## Global Constraints

- Work on branch `annoyance-benchmarks`. The first commit holds this plan. Don't push.
- New source files carry the SPDX header (`Apache-2.0`, `2026 The Gild contributors`).
- In the development container, run cargo with `CARGO_BUILD_JOBS=2` and without `RUSTFLAGS`.
- Run benchmarks one at a time with nothing else running, including builds and rust-analyzer.

## Review Focus

1. Every variant in a comparison must return the same answer. Tasks 2 and 3 assert this before timing anything.
2. Inputs must vary within a batch, or the engine can optimise for a single value.
3. The handwritten equality must agree with `isEqual`, including for nested values.
4. The build-once variants must not include the build in their timings. The warmup covers the lazy variant's first call.

---

### Task 1: Repair `make benchmark`

**Files:**
- Modify: `benchmark/list/Makefile`

- [x] **Step 1:** Confirm that `make benchmark` fails at the `erlang` goal.
- [x] **Step 2:** Remove the `erlang` goal and its entry in `build`. Correct the messages, which say `test/language`.
- [x] **Step 3:** Run `make benchmark` and check that all three runtimes finish.
- [x] **Step 4: Commit** with the message `Remove the Erlang goal from the list benchmark`

### Task 2: Repeated work

**Files:**
- Create: `benchmark/repeated_work/` with `gild.toml`, `manifest.toml`, `.gitignore` and `Makefile`
- Create: `src/repeated_work.gild` (an empty `main`, as in `benchmark/list`)
- Create: `test/batch.gild`, `test/builders.gild`, `test/once_ffi.mjs`, `test/repeated_work_test.gild`

**Interfaces:**
- `batch.batch(inputs: List(a), rounds: Int, fun: fn(a) -> Int) -> fn(Nil) -> Int` calls `fun` on each input in turn, `rounds` times, and returns the sum.

- [x] **Step 1: Set up the project**

Use `target = "javascript"` and a current `gleam_stdlib` if `gleamy_bench` allows it. The prototype used 0.59.0, the version locked by `benchmark/list`. Record the version used, since the dict implementation affects the results.

- [x] **Step 2: Write `batch` and the baseline**

The baseline calls a function that returns its input unchanged, with nothing allocated.

- [x] **Step 3: Write the lookup table cases**

| Variant | 10 entries | 100 entries | 1,000 entries |
|---|---|---|---|
| Dict rebuilt on each call | yes | yes | yes |
| List scan with `list.key_find` | yes | yes | yes |
| `case` function | yes | yes | no: too much source to maintain |
| Dict built at load | yes | yes | yes |
| Dict built lazily | yes | yes | yes |

Look up the first, middle and last keys and one missing key in each batch.

- [x] **Step 4: Write the JavaScript object cases**

Compare creating the object on each call, at load, and lazily:

- `RegExp`: match `[0-9]+` against several short strings. Also include a longer pattern, such as an email address. Engines may cache compiled patterns, so the gap may be smaller than expected.
- `Intl.NumberFormat`: format several numbers with a fixed locale (`en-GB`), so results don't depend on the machine.

Use FFI for both. This avoids a dependency, and measures the engine rather than a wrapper.

- [x] **Step 5: Assert that the variants agree**

At the start of `main`, assert that every variant gives the same answer for every input.

- [x] **Step 6: Run on all three runtimes**

Report `Min`, `P(50)`, `P(99)` and `SDPercent`. Use a duration of 1,000 ms and a warmup of 100 ms, as in `benchmark/list`. Choose `rounds` so that each timed batch takes at least 0.05 ms, which is 100 times Deno's clock step.

- [x] **Step 7: Commit** with the message `Benchmark work repeated on each call`

**Changes made while doing this task:**

- `batch.gild` also has `check`, which runs Step 5, and `measure`. `measure` doubles `rounds` until a batch takes at least 0.2 ms, then reports nanoseconds per call, because one number of rounds can't suit both a 15 ns `case` and an 80 µs rebuild.
- `check` runs every case through `batch` before anything is timed. Otherwise the engine could inline only the first cases into the loop, which would favour them.
- `string_ffi.mjs` makes lookup keys like strings read at runtime, and table keys like literals. With literal lookup keys, engines compare pointers: the 100-entry `case` took 14 ns on Node instead of 155 ns.

### Task 3: Custom type equality

**Files:**
- Create: `benchmark/equality/`, laid out as in Task 2, with its own copy of `batch.gild`
- Create: `test/shapes.gild` (types and handwritten equality functions)
- Create: `test/equality_test.gild`

- [x] **Step 1: Define the shapes**

| Shape | Why |
|---|---|
| Two `Int` fields | Small and common |
| Twelve fields of mixed primitive types | Cost of looping over keys |
| Records nested four deep | Cost of the work stack |
| Type with several variants, some without fields | Tag checks and shared constants |
| Record holding a list of 100 records | Lists inside custom types |

- [x] **Step 2: Write the equality functions by hand**

Write them as a compiler could generate them: check the variant, compare primitive fields directly, call the matching function for known custom types, and use `==` for anything else.

- [x] **Step 3: Choose the pairs**

For each shape: the same reference, equal but separate values, values that differ in the first field, and values that differ in the last field. `isEqual` compares the last field first, because it takes values from the end of a stack, so the position of the difference matters.

- [x] **Step 4: Assert that both methods agree** for every pair, before timing.

- [x] **Step 5: Run on all three runtimes**, with the same settings as Task 2.

Check that the handwritten results aren't just the work being optimised away: they should rise with the number of fields, and stay above the baseline.

- [x] **Step 6: Commit** with the message `Benchmark custom type equality`

**Changes made while doing this task:**

- The handwritten functions check for the same reference first, as `isEqual` does.
- The type with several variants has two more kinds of pair: different variants, and variants without fields.
- `batch.gild` now separates timing from printing, so that one table can hold several kinds of pair. Both projects have the same copy.

### Task 4: Run everything and record the results

**Files:**
- Modify: `Makefile` (`benchmark` goal)
- Create: `benchmark/README.md`
- Modify: `docs/annoyances.md`

- [x] **Step 1:** Make the `benchmark` goal run all three projects, one after the other.
- [x] **Step 2:** Run the two new projects three times. If the medians differ by more than 10% between runs, find out why before recording anything.
- [x] **Step 3:** In `benchmark/README.md`, record what each project measures, how to run it, and the results, with the date, CPU, runtime versions and `gleam_stdlib` version.
- [x] **Step 4:** In `docs/annoyances.md`, add a sentence with the main finding to each of the two entries, and link to the README. Add the cases that proved slow as examples beside regex compilation. If a case turns out not to be slow, say so.
- [x] **Step 5: Commit** with the message `Record the annoyance benchmark results`

**Changes made while doing this task:**

- Before the runs, `equality` gained a third variant: a copy of `isEqual` with a shortcut for lists and custom types. It gave the same answers as the real one for 1.2 million generated pairs.
- 27 of 285 medians differed by more than 10% between runs. Garbage collection explains the shortcut cases on Node and Deno. The README says how far to trust the results.

### Task 5: Final check

- [x] `make benchmark` finishes from a clean checkout.
- [x] `gild format --check` passes in both new projects.
- [x] `git status` shows no build output.
- [x] Ask before merging into `main`.
