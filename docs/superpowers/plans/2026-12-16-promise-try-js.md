<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# promise.try_js Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `promise.try_js` to gild_stdlib so FFI functions that return a `JsPromise` no longer have to turn synchronous throws into rejections by hand, then use it in `gild/fetch` and in qracker-gild's Cloudflare bindings.

**Architecture:** `try_js` is written in Gild, in `gild/promise`, as an `async fn` that combines the two existing pieces: `js_error.try` catches a synchronous throw from the thunk, and `promise.from_js` handles a rejection. It needs no new JS, so the existing rule from `js_error.try` (Gleam crashes like `panic` and `?` control flow are not caught) carries over unchanged. FFI files then return the raw promise, and callers write `promise.try_js(fn() { raw(x) })` where they used to write `promise.from_js(raw(x))`.

**Tech Stack:** Gild (gild_stdlib, bundled into the `gild` binary by `compiler-cli/build.rs`), gleeunit, Node.

**Spec:** `../gild-findings-from-qracker-rebuild.md` item 1, and the GILD-FINDINGS.md entry "FFI returning `JsPromise` must turn synchronous throws into rejections by hand" (`../qracker-gild/GILD-FINDINGS.md:326`).

## Global Constraints

- Signature, verbatim from the finding: `promise.try_js(fn() -> JsPromise(a)) -> Promise(Result(a, JsError))`.
- A synchronous throw is caught "like `js_error.try`": Gleam crashes (`panic`, `todo`, `assert`, `let assert`) and `TryReturn` are not turned into `Error`.
- `promise.from_js` stays, with the same behaviour. It is still the right call for a promise you already have.
- gild_stdlib version goes from 0.4.0 to 0.5.0 (new public function; the uint8_array addition set this pattern in f5b1d9661).
- New files and edited files keep their SPDX headers.
- Build the compiler with `cargo build --release` in `gild/`; qracker-gild's Makefile uses `$(HOME)/rug/gild/target/release/gild`. `gild` is not on PATH.

## Review Focus

- A thunk that throws a non-`Error` value (a string, `undefined`): expected `Error(reason)` with the thrown value kept as is. Test in Task 1.
- A thunk that runs Gild code which panics: expected the returned promise to reject (still a crash), not `Error`. Test in Task 1.
- The thunk is called before `try_js` returns, not on a later tick, so code that depends on the call starting right away (`ctx.waitUntil`, request bodies) behaves as before. Test in Task 1.
- A body that was already read: `fetch.text` still returns `BodyError`, now through `try_js`. Covered by the existing `body_read_twice_test` in Task 2.
- qracker-gild picks up the new stdlib only after the compiler is rebuilt and the manifest is refreshed; a stale `_gild/packages/gild_stdlib` would fail to compile with "unknown function try_js". Checked in Task 3, Step 1.

---

### Task 1: Add `promise.try_js` to gild_stdlib

**Files:**
- Modify: `stdlib/gild_stdlib/src/gild/promise.gleam`
- Modify: `stdlib/gild_stdlib/src/gild/js_error.gleam:~83` (doc comment of `try`)
- Modify: `stdlib/gild_stdlib/gild.toml:5`
- Modify: `CHANGELOG.md` (Unreleased → Compiler, next to the gild_stdlib 0.4.0 entry)
- Test: `stdlib/gild_stdlib/test/gild/promise_test.gleam`, `stdlib/gild_stdlib/test/gild/promise_test_ffi.mjs`

**Interfaces:**
- Consumes: `js_error.try(run: fn() -> a) -> Result(a, JsError)`, `promise.from_js(JsPromise(a)) -> Promise(Result(a, JsError))`.
- Produces: `pub fn try_js(run: fn() -> JsPromise(a)) -> Promise(Result(a, JsError))` in `gild/promise`.

- [ ] **Step 1: Add the test FFI helpers**

In `promise_test_ffi.mjs` add:

```js
export const js_throw_error = (message) => { throw new Error(message); };
export const js_throw_value = (value) => { throw value; };
// Records that the thunk ran before `try_js` returned.
let calls = 0;
export const count_call = () => { calls += 1; return Promise.resolve(calls); };
export const call_count = () => calls;
```

- [ ] **Step 2: Write the failing tests**

Add the externals (`js_throw_error(message: String) -> JsPromise(a)`, `js_throw_value(value: String) -> JsPromise(a)`, `count_call() -> JsPromise(Int)`, `call_count() -> Int`) and these tests to `promise_test.gleam`. Write them as `pub async fn ... -> Nil` with `await`, as `fetch_test.gleam` does; leave the existing `then`-style tests alone.

```gleam
pub async fn try_js_fulfilled_test() -> Nil {
  assert await promise.try_js(fn() { js_resolve(42) }) == Ok(42)
}

pub async fn try_js_rejected_test() -> Nil {
  let assert Error(reason) = await promise.try_js(fn() { js_reject("boom") })
  assert js_error.message(reason) == "boom"
}

pub async fn try_js_synchronous_throw_test() -> Nil {
  let assert Error(reason) =
    await promise.try_js(fn() { js_throw_error("boom") })
  assert js_error.message(reason) == "boom"
}

pub async fn try_js_keeps_a_thrown_non_error_test() -> Nil {
  let assert Error(reason) =
    await promise.try_js(fn() { js_throw_value("boom") })
  assert decode.run(js_error.to_dynamic(reason), decode.string) == Ok("boom")
}

pub async fn try_js_never_rejects_on_a_throw_test() -> Nil {
  assert !await is_rejecting(promise.try_js(fn() { js_throw_error("boom") }))
}

pub async fn try_js_panic_is_still_a_crash_test() -> Nil {
  let run: fn() -> JsPromise(Nil) = fn() { panic as "bug" }
  assert await is_rejecting(promise.try_js(run))
}

pub fn try_js_calls_the_thunk_right_away_test() {
  let before = call_count()
  let _ = promise.try_js(count_call)
  assert call_count() == before + 1
}
```

- [ ] **Step 3: Run the tests to see them fail**

Run: `cargo build --release && cd stdlib/gild_stdlib && ../../target/release/gild test`
Expected: compile error, `try_js` is not a function of module `gild/promise`.

- [ ] **Step 4: Implement `pub async fn try_js(run: fn() -> JsPromise(a)) -> Result(a, JsError)` in `promise.gleam`**

An `async fn` whose declared result is `Result(..)` has the type `fn(..) -> Promise(Result(..))`, which is the required signature. Body: `case js_error.try(run)`; `Ok(p)` → `await from_js(p)`; `Error(e)` → `Error(e)`. The code before the first `await` runs synchronously, which is what the last test checks.

Doc comment: say what it catches (a throw before the promise exists, and a rejection), that Gleam crashes are not caught (same wording as `js_error.try`), and show the FFI pattern:

```gleam
@external(javascript, "./ffi.mjs", "first")
fn first_raw(statement: Statement) -> JsPromise(Row)

pub fn first(statement: Statement) -> Promise(Result(Row, JsError)) {
  promise.try_js(fn() { first_raw(statement) })
}
```

and that the FFI function then needs no `try`/`catch`. Change the `from_js` doc example to the same `try_js` form and add one sentence: use `from_js` for a promise you already have, `try_js` when calling the JS function that makes it. In `js_error.gleam`, change "use `promise.from_js` for that" to "use `promise.try_js` for that".

- [ ] **Step 5: Run the tests to see them pass**

Run: `cargo build --release && cd stdlib/gild_stdlib && ../../target/release/gild test`
Expected: all tests pass, including the seven new ones.

- [ ] **Step 6: Bump the version and add the changelog entry**

`gild.toml`: `version = "0.5.0"`. CHANGELOG, after the 0.4.0 bullet:

```markdown
- gild_stdlib 0.5.0 adds `promise.try_js`, which calls a JavaScript function
  that returns a promise and turns both a synchronous throw and a rejection
  into `Error`. FFI functions no longer need a `try`/`catch` that returns
  `Promise.reject`.
```

- [ ] **Step 7: Run the compiler tests that cover bundling**

Run: `cargo test --quiet -p gleam-cli dependencies`
Expected: PASS (the bundled package list reads the new version without a snapshot change; if a snapshot names 0.4.0 for gild_stdlib, accept the update with `cargo insta review` and check that the version is the only change).

- [ ] **Step 8: Commit**

```bash
git add stdlib/gild_stdlib CHANGELOG.md
git commit -m "Add promise.try_js to gild_stdlib"
```

### Task 2: Use `try_js` in `gild/fetch`

**Files:**
- Modify: `stdlib/gild_stdlib/src/gild/fetch_ffi.mjs` (`fetch_raw`, `read_text`)
- Modify: `stdlib/gild_stdlib/src/gild/fetch.gleam:68,101` (`text`, `send_raw`)
- Test: `stdlib/gild_stdlib/test/gild/fetch_test.gleam` (existing tests, unchanged)

**Interfaces:**
- Consumes: `promise.try_js` from Task 1.
- Produces: nothing new; `gild/fetch`'s public API is unchanged.

- [ ] **Step 1: Remove the `try`/`catch` from `fetch_raw` and `read_text`**

Each becomes a plain call that returns the promise. Replace the comment above `fetch_raw` with one line saying `fetch.gleam` calls these through `promise.try_js`, so a throw becomes an `Error`.

- [ ] **Step 2: Call them through `try_js`**

In `text`: `await promise.try_js(fn() { read_text(response.body) })`. In `send_raw`: `await promise.try_js(fn() { fetch_raw(url, method, request.headers, body, has_body) })`. `bits` and `read_bytes` (already an `async` JS function, so it can't throw synchronously) switch to `try_js` too so every body reader reads the same way.

- [ ] **Step 3: Run the stdlib tests**

Run: `cargo build --release && cd stdlib/gild_stdlib && ../../target/release/gild test`
Expected: all pass, in particular `body_read_twice_test`, `connection_refused_test` and `get_with_body_is_network_error_test`.

- [ ] **Step 4: Commit**

```bash
git add stdlib/gild_stdlib/src/gild/fetch.gleam stdlib/gild_stdlib/src/gild/fetch_ffi.mjs
git commit -m "Use promise.try_js in gild/fetch"
```

### Task 3: Use `try_js` in qracker-gild's Cloudflare bindings

Repository: `/Users/jeffmastry/rug/qracker-gild`.

**Files:**
- Modify: `gild.toml:7`, `manifest.toml` (gild_stdlib requirement and locked version)
- Modify: `src/cloudflare/d1_ffi.mjs`, `cache_ffi.mjs` (delete `attempt`), `fetcher_ffi.mjs`, `rate_limit_ffi.mjs`, `worker_ffi.mjs` (`read_text`): drop every `try`/`catch` that returns `Promise.reject`
- Modify: `src/cloudflare/d1.gild:52-72`, `cache.gild:21-39`, `fetcher.gild:27`, `rate_limit.gild:25`, `worker.gild:76`: `promise.from_js(raw(..))` → `promise.try_js(fn() { raw(..) })`
- Modify: `GILD-FINDINGS.md:326-333` (Status line), `../gild-findings-from-qracker-rebuild.md` (tick item 1)
- Test: existing tests under `test/cloudflare/` and `test/worker/`, in particular `test/cloudflare/d1_test.gild:74`

**Interfaces:**
- Consumes: `promise.try_js` from Task 1 (gild_stdlib ≥ 0.5.0).

- [ ] **Step 1: Require gild_stdlib 0.5.0 and check it resolves**

`gild.toml`: `gild_stdlib = ">= 0.5.0 and < 1.0.0"`. Run `make build` (uses the release binary from Task 1).
Expected: `manifest.toml` now locks gild_stdlib 0.5.0 and `_gild/packages/gild_stdlib/src/gild/promise.gleam` contains `pub async fn try_js`. If the manifest keeps 0.4.0, run `$(HOME)/rug/gild/target/release/gild update gild_stdlib`.

- [ ] **Step 2: Confirm the regression guard passes before the change**

`test/cloudflare/d1_test.gild:74` (`synchronous_throw_is_error_test`) already covers this: the fake in `fakes_ffi.mjs:25` throws synchronously for SQL `"throw"`. Run `make test`.
Expected: PASS (today `attempt` handles the throw). It must still pass after Step 3.

- [ ] **Step 3: Switch the five bindings to `try_js`**

Apply the file list above. `d1_ffi.mjs` and `cache_ffi.mjs` keep their `.then(..)` reshaping; only the `attempt(() => ..)` wrapper goes, leaving `statement.first().then(..)`. Delete the comments that explain the wrapper ("Every failure, including a synchronous throw, becomes a rejection", "a non-Request value could throw, so every failure becomes a rejection"). `crypto.gild` uses `let assert` on the result and `analytics_engine`'s `write_data_point` returns no promise; leave both.

- [ ] **Step 4: Run the tests**

Run: `make test`
Expected: all pass, including the Step 2 test. Then `grep -n "Promise.reject" src/cloudflare/*.mjs` prints nothing.

- [ ] **Step 5: Mark the finding resolved**

`GILD-FINDINGS.md:333`: `- Status: fixed in gild_stdlib 0.5.0 (\`promise.try_js\`); bindings no longer catch.` In `../gild-findings-from-qracker-rebuild.md`, change item 1's `- [ ]` to `- [x]`.

- [ ] **Step 6: Commit**

```bash
git add gild.toml manifest.toml src/cloudflare GILD-FINDINGS.md
git commit -m "Use promise.try_js in the Cloudflare bindings"
```
