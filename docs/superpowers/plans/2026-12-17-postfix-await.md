<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Postfix `.await` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace prefix `await e` with postfix `e.await`, resolved by the type checker, and convert all existing Gild code.

**Architecture:** The parser already reads `x.await` as `UntypedExpr::FieldAccess`. The type checker turns it into the existing `TypedExpr::Await` when the container is a `Promise`, a `JsPromise` or of unknown type, so code generation doesn't change. Postfix is added first, next to prefix. Then a temporary AST-based converter rewrites every `.gild`/`.gleam` source, and then prefix `await` becomes a parse error and `UntypedExpr::Await` is deleted.

**Tech Stack:** Rust (gleam-core, gleam-format, gleam-language-server, gleam-cli), insta snapshots, Gild test projects.

**Spec:** `../DESIGN.md`, section "Postfix `.await` (proposed 2026-12-16)" (in `/Users/jeffmastry/rug/DESIGN.md`).

## Global Constraints

- D2: no valid Gleam code may change meaning. `promise.await(p, f)` (gleam_javascript's module function) and a record field named `await` must keep working.
- Resolution order for `x.await`: module select if `x` is a module; await if `x: Promise(a)`; await if `x`'s type is unknown (it unifies with `Promise(a)`); otherwise ordinary field access.
- Pipes: `a |> f.await` is `(a |> f).await`; `a |> f.await?` is `((a |> f).await)?`.
- Prefix `await` is removed, not kept. A prefix `await e` is a parse error whose hint shows `e.await`, with an LSP quick fix.
- `async` stays a contextual keyword before `fn`. D3's `await` rules are deleted: the contextual keyword, the same-line exception and the "Unknown variable `await`" hint.
- Unchanged: the typing rules (`.await` only directly inside an `async` body, `JsPromise` is an error with the `from_js` hint), the generated JS (`unwrap(await e)`), evaluation order, and the `use` callback limitation.
- Work on a branch `postfix-await` in `/Users/jeffmastry/rug/gild`; qracker-gild (Task 5) on a branch of the same name in its own repo.

## Review Focus

1. A local variable that shadows a module name: `let promise = load()` then `promise.await` must await (a variable wins over a module, as for any field access). Test in Task 1.
2. `x.await` on a non-promise, non-record value (`1.await`): give `AwaitNonPromise`, not "Int has no field `await`". Test in Task 1.
3. `.await` on a `case` or block: `case x { _ -> p }.await` and `{ p }.await` must parse, type-check and format stably, because the converter produces them from `await case ...` and `await { ... }`. Tests in Tasks 1 and 3.
4. A record whose field `await` holds a function, used as a pipe step: `a |> cfg.await` must stay a call of the field. Test in Task 2.
5. A converted file with prefix `await` and `?` in one chain: `await f()?.name` must become `f().await?.name`, not `f()?.name.await`. Test in Task 3.

---

### Task 1: `.await` in expressions

**Files:**
- Modify: `compiler-core/src/type_/expression.rs` (`infer_field_access` ~1615, `infer_await` ~1302)
- Test: `compiler-core/src/type_/tests/async_.rs`, `compiler-core/src/javascript/tests/async_.rs`, `format/src/tests/async_.rs`

**Interfaces:**
- Produces: `ExprTyper::check_await(&mut self, location: SrcSpan, keyword_location: SrcSpan, value: TypedExpr) -> TypedExpr`. It checks the await context, purity and `Promise`/`JsPromise` type, and builds `TypedExpr::Await { location, type_, value }`. Errors about the await (`AwaitOutsideAsyncFunction`, `AwaitJsPromise`) are reported at `keyword_location` (the `await` label); `AwaitNonPromise` stays at the value's location.
- Produces: `ExprTyper::is_module_name(&self, name: &str) -> bool`: true when `name` isn't in local scope and is an imported module alias. Task 2 uses it.

- [ ] **Step 1: Write the failing type tests** in `type_/tests/async_.rs`:
  - `postfix_await_gives_the_promise_value`: `async fn one() { 1 }` / `pub async fn main() { one().await + 1 }` infers `main: fn() -> Promise(Int)`.
  - `postfix_await_then_try`: `async fn get() { Ok(1) }` / `pub async fn main() { let x = get().await?; Ok(x) }` infers `fn() -> Promise(Result(Int, a))`.
  - `postfix_await_twice`: `pub async fn main(p: Promise(Promise(Int))) { p.await.await }` infers `fn(Promise(Promise(Int))) -> Promise(Int)`.
  - `postfix_await_unknown_type`: `pub fn main() { async fn(p) { p.await } }` infers `fn() -> fn(Promise(a)) -> Promise(a)`.
  - `postfix_await_on_shadowing_variable` (Review Focus 1): dependency module `promise` with `pub fn await(p, f) { f(p) }`, main imports it and has `pub async fn main(promise: Promise(Int)) { promise.await }`, and expects `fn(Promise(Int)) -> Promise(Int)`. Use `assert_module_infer!(("promise", "..."), "...", vec![...])`.
  - `module_function_named_await_is_a_module_select`: same dependency, `pub fn main() { promise.await(1, fn(x) { x }) }` infers `fn() -> Int`.
  - `record_field_named_await`: `pub type R { R(await: Int) }` / `pub fn main(r: R) { r.await }` infers `fn(R) -> Int`.
  - `case_postfix_await` (Review Focus 3): `pub async fn main(p: Promise(Int)) { case p { x -> x }.await }` infers `fn(Promise(Int)) -> Promise(Int)`.
  - Error snapshots with `assert_js_module_error!`: `postfix_await_outside_async` (`fn main(p: Promise(Int)) { p.await }`), `postfix_await_in_use_callback`, `postfix_await_on_js_promise`, `postfix_await_on_int` (Review Focus 2: `async fn main() { 1.await }` must snapshot the `AwaitNonPromise` message).

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p gleam-core type_::tests::async_::postfix`
Expected: FAIL. Field access on `Promise` reports an unknown field `await`.

- [ ] **Step 3: Implement.** Move the body of `infer_await` into `check_await`, so `infer_await` infers its value and calls it. In `infer_field_access`, when `label == "await"` and `record` is `Ok`, and `collapse_links(record.type_())` is a prelude `Promise`, a `JsPromise` or an unbound variable, register the variable reference as the record-access branch does and return `check_await(location, label_location, record)`. When `label == "await"` and both record and module access fail, report `AwaitNonPromise { location: container_location, type_ }` in place of the field error, if the container type is known.

- [ ] **Step 4: Run the type tests and see them pass**

Run: `cargo test -p gleam-core type_::tests::async_` then `cargo insta review` and accept only the four new error snapshots.
Expected: PASS.

- [ ] **Step 5: Write JS and formatter tests.**
  - `javascript/tests/async_.rs`: `postfix_await` (`async fn f() { 1 }` / `pub async fn main() { f().await }`) and `postfix_await_then_try`. Their generated JS must match the existing prefix snapshots `await_...` byte for byte below the source section. Compare them by eye.
  - `format/src/tests/async_.rs`: `postfix_await_is_unchanged` with `assert_format!` for `f(x).await?`, `get(id).await?.name`, `case p { x -> x }.await`, `{ p }.await`, and a call long enough to break its arguments followed by `.await?`. `.await?` must stay on the closing `)` line.

- [ ] **Step 6: Run, accept new snapshots, run the full core suite**

Run: `cargo test -p gleam-core javascript::tests::async_ && cargo test -p gleam-format && cargo insta review`, then `cargo test -p gleam-core`.
Expected: PASS, with no changed existing snapshots.

- [ ] **Step 7: Commit**: `git commit -am "Type-check postfix .await"`

### Task 2: `.await` in pipes

**Files:**
- Modify: `compiler-core/src/type_/pipe.rs` (~line 98, where `?` is peeled)
- Test: `compiler-core/src/type_/tests/async_.rs`, `compiler-core/src/javascript/tests/async_.rs`

**Interfaces:**
- Consumes: `check_await`, `is_module_name` (Task 1); `ExprTyper::do_infer_call_with_known_fun` (existing).
- Produces: `PipeTyper::infer_apply_pipe_to_typed(&mut self, function: TypedExpr) -> TypedExpr`, the typed-function counterpart of `infer_apply_pipe`.

- [ ] **Step 1: Write the failing tests**
  - `pipe_postfix_await`: `async fn f(x: Int) { x + 1 }` / `pub async fn main() { 1 |> f.await }` infers `fn() -> Promise(Int)`.
  - `pipe_postfix_await_try`: `async fn f(x: Int) { Ok(x) }` / `pub async fn main() { let y = 1 |> f.await?; Ok(y) }` infers `fn() -> Promise(Result(Int, a))`.
  - `pipe_into_module_function_named_await`: dependency `m` with `pub fn await(x: Int) { x }`; `pub fn main() { 1 |> m.await }` infers `fn() -> Int`.
  - `pipe_into_record_field_named_await` (Review Focus 4): `pub type C { C(await: fn(Int) -> Int) }` / `pub fn main(c: C) { 1 |> c.await }` infers `fn(C) -> Int`.
  - JS: `pipe_postfix_await` snapshot. The step compiles to `unwrap(await f(1))` (via `PromiseLayer`, as for prefix).

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p gleam-core type_::tests::async_::pipe_`
Expected: the first two FAIL (calling `f.await` as a function); the last two PASS already.

- [ ] **Step 3: Implement.** After `?` is peeled, peel a step `FieldAccess { label: "await", container, .. }` unless `container` is a `Var` for which `is_module_name` is true. For a peeled step, infer `container` once. If its type is a custom type with a field `await`, build the record access from the typed container and pipe into it. Otherwise pipe into the typed container and wrap the step in `check_await(step_location, label_location, call)`. Both pipe through `infer_apply_pipe_to_typed`. Apply the peeled `?` after the await.

- [ ] **Step 4: Run tests, accept the new JS snapshot, run the core suite**

Run: `cargo test -p gleam-core && cargo insta review`
Expected: PASS, with no changed existing snapshots.

- [ ] **Step 5: Commit**: `git commit -am "Postfix .await in pipeline steps"`

### Task 3: Convert Gild sources with a temporary converter

**Files:**
- Create: `compiler-core/src/fix_await.rs` (registered in `compiler-core/src/lib.rs`)
- Modify: `compiler-cli/src/lib.rs` (hidden `FixAwait` command), `compiler-cli/src/main.rs` or wherever commands dispatch
- Convert: every `.gild`/`.gleam` under `stdlib/` and `test/` that `grep -rlw await` finds, excluding `build/`. Markdown code examples in `README.md` and `stdlib/README.md` are converted by hand.

**Interfaces:**
- Produces: `pub fn prefix_awaits_to_postfix(src: &str) -> Result<String, crate::parse::error::ParseError>`. It parses with the current parser and collects every `UntypedExpr::Await { location, value }` with an `UntypedExprFolder` (`fold_await`). For each one it deletes `location.start..value.location().start` and inserts `.await` at `value.location().end`, applying the edits from the end of the file backwards.
- Produces: `gild fix-await <paths>...` (hidden). It walks the given files and directories for `.gild`/`.gleam`, skips `build/`, and rewrites files in place, printing each changed path. Deleted in Task 4.

- [ ] **Step 1: Write the failing tests** in `fix_await.rs` (`#[cfg(test)]`, plain `assert_eq!`):
  - `await f()` → `f().await`
  - `await f()?.name` → `f().await?.name` (Review Focus 5)
  - `await a.b(c).d` → `a.b(c).d.await`
  - `await await p` → `p.await.await`
  - `await { p }` → `{ p }.await`, `await case x { _ -> p }` → `case x { _ -> p }.await`
  - `promise.await(p, f)` and `use x <- promise.await(p)` unchanged
  - Each output parses and has no `UntypedExpr::Await`.

- [ ] **Step 2: Run and see them fail**: `cargo test -p gleam-core fix_await`. Expected: FAIL, the function isn't defined.

- [ ] **Step 3: Implement `prefix_awaits_to_postfix` and the hidden command.**

- [ ] **Step 4: Run tests and see them pass**: `cargo test -p gleam-core fix_await`

- [ ] **Step 5: Convert and verify.** Run `cargo run -- fix-await stdlib test`, then `cargo run -- format stdlib test` for each project that has a gild.toml or gleam.toml. Hand-convert the README examples. Then:

Run: `grep -rnwE 'await [a-z{#\[]' --include=*.gild --include=*.gleam stdlib test | grep -v /build/` (expected: no output), then `make test`.
Expected: PASS (language tests, javascript_prelude, project tests, typescript_declarations).

- [ ] **Step 6: Commit**: `git commit -am "Convert Gild sources to postfix .await"`

### Task 4: Remove prefix `await`

**Files:**
- Modify: `compiler-core/src/parse.rs` (unit parser ~604-630, `misplaced_await` ~4868, `in_async_function`, `await_operand`, anonymous fn ~2377), `compiler-core/src/parse/error.rs`
- Modify: delete `UntypedExpr::Await` from `ast/untyped.rs` and every match arm the compiler then flags (`ast.rs`, `ast_folder.rs`, `call_graph.rs`, `type_/pipe.rs`, `type_/expression.rs`, `format/src/lib.rs` including `await_`)
- Modify: `compiler-core/src/error.rs` (~3543, the "Unknown variable `await`" hint; the `AwaitOutsideAsyncFunction` wording names `.await`), `compiler-core/src/type_/error.rs` doc comments
- Delete: `compiler-core/src/fix_await.rs` and the `FixAwait` command
- Convert by hand: Gild source inside Rust test strings in `compiler-core/src/{type_,parse,javascript}/tests/{async_,try_}.rs`, `build/native_file_copier/tests.rs`, `format/src/tests/{async_,try_,use_}.rs`, `language-server/src/tests/action.rs`, and doc comments that show prefix `await`
- Test: `compiler-core/src/parse/tests/async_.rs`

**Interfaces:**
- Produces: `ParseErrorType::PrefixAwait { operand: SrcSpan }`. The error's location is the `await` name. `operand` is the expression the old rule would have awaited (the call chain before the first `?`). Message: "`await` goes after the value". Hint: "Write `value.await` instead of `await value`." Task 6 uses `operand` for the quick fix.

- [ ] **Step 1: Write the failing parse tests** (replace the prefix tests in `parse/tests/async_.rs`):
  - Error snapshots: `prefix_await_is_an_error` (`async fn main() { await f() }`), `prefix_await_outside_async_is_an_error` (`fn main() { await f() }`).
  - `assert_parse_module!` must succeed for: `await_is_a_name` (`fn main() { let await = 1 await }`), `await_call_is_a_call` (`fn main() { await(1) }`), `async_fn_postfix_await` (`async fn main() { f().await? }`).
  - `prefix_await_operand_stops_before_try`: parsing `async fn main() { await f()?.x }` yields `PrefixAwait` with `operand` covering exactly `f()`.

- [ ] **Step 2: Run and see them fail**: `cargo test -p gleam-core parse::tests::async_`

- [ ] **Step 3: Implement.** An `await` name at the start of a unit is a `PrefixAwait` error when `misplaced_await` would be true, in async and non-async functions alike. Parse the operand with the existing `await_operand` stop-at-`?` flag to get its span. Delete `in_async_function` and the async branch. Then delete `UntypedExpr::Await`, `infer_await` and the fix-await converter, and let the compiler errors list the arms to remove.

- [ ] **Step 4: Convert the Rust test sources and regenerate snapshots.** Each `await e` becomes `e.await`.

Run: `cargo test --workspace` then `cargo insta review`.
Expected: in changed `.snap` files, only the `----- SOURCE CODE` section differs, and the generated JS and error text are identical. The exceptions are the deleted D3 tests (misplaced-await and unknown-variable-hint snapshots, which are removed with `cargo insta test --unreferenced=delete`) and the new parse-error snapshots.

- [ ] **Step 5: Run everything**: `make test`. Expected: PASS, and `cargo clippy` is clean.

- [ ] **Step 6: Commit**: `git commit -am "Remove prefix await"`

### Task 5: Convert qracker-gild

**Files:**
- Convert: `/Users/jeffmastry/rug/qracker-gild/src/**/*.gild`, `test/**/*.gild`; any `await` examples in its `README.md`/`GILD-FINDINGS.md`

Use a build of the gild commit from **Task 3** (the converter exists only there): `git -C /Users/jeffmastry/rug/gild checkout <task-3 commit> && cargo build --release`.

- [ ] **Step 1:** In qracker-gild, `git checkout -b postfix-await`, then `$GILD fix-await src test` with the Task 3 binary.
- [ ] **Step 2:** Rebuild gild at the head of `postfix-await` (`cargo build --release`) and run `make test` in qracker-gild. Expected: format check and tests PASS.
- [ ] **Step 3:** Where a chain was split only because prefix `await` couldn't sit in a pipe (the `let text = await body.text(rq.body)?` pattern), leave it. Rewriting into pipelines is separate work.
- [ ] **Step 4: Commit** in qracker-gild: `git commit -am "Use postfix .await"`

### Task 6: Language server

**Files:**
- Modify: `language-server/src/engine.rs` (`code_actions` ~488), `language-server/src/code_action.rs` (make-async ~10934, extract function ~11345), `language-server/src/completer.rs` (`completion_field_accessors` ~1237)
- Test: `language-server/src/tests/action.rs`, `language-server/src/tests/completion.rs`

**Interfaces:**
- Consumes: `ParseErrorType::PrefixAwait { operand }` (Task 4).
- Produces: `code_action_prefix_await(error: &Option<Error>, params: &lsp::CodeActionParams, actions: &mut Vec<CodeAction>)`. Title "Move `await` after the value". Its edits delete `await_location.start..operand.start` and insert `.await` at `operand.end`, with line numbers built from the `src` in `Error::Parse`. It runs before `module_for_uri`, so it works on a module that has never compiled.

- [ ] **Step 1: Write failing tests**
  - action: `prefix_await_quick_fix` on `async fn main() { await f()?.x }` gives `f().await?.x`.
  - action: `make_function_async_from_postfix_await` on `fn main() { f().await }` gives `async fn main() ...`. Delete the tests that start from "Unknown variable `await`".
  - action: the existing extract-function async tests now expect the call written as `extracted(..).await`.
  - completion: `postfix_await_completion` for `async fn main(p: Promise(Int)) { p. }` includes the item `await`. For `fn main(p: Int) { p. }`, `await` is absent.
- [ ] **Step 2: Run and see them fail**: `cargo test -p gleam-language-server`
- [ ] **Step 3: Implement.** Make-async drops its `UnknownVariable { name: "await" }` branch. Extract function emits `.await` after the call in place of the `"await "` prefix. The completer adds an `await` item (kind keyword, detail "await the promise") when `collapse_links(type_)` is the prelude `Promise`.
- [ ] **Step 4: Run, review snapshots, run the workspace**: `cargo test --workspace && cargo insta review`. Expected: PASS.
- [ ] **Step 5: Commit**: `git commit -am "Language server support for postfix .await"`

### Task 7: Documentation

**Files:**
- Modify: `/Users/jeffmastry/rug/DESIGN.md`, `CHANGELOG.md`, `/Users/jeffmastry/rug/gild-findings-from-qracker-rebuild.md` (finding 5)

- [ ] **Step 1:** DESIGN.md changes:
  - Rewrite D3 so only `async` is contextual; prefix `await` is a parse error.
  - Change the Syntax example, the Known-limitation example and the `?` section's "With `await`" bullet to `.await`.
  - In "Postfix `.await`", change "(proposed 2026-12-16)" to "(done <date>)".
  - Change the Tooling bullets that name prefix `await`.
  - Add phase 11 with a one-line status.
  - Remove postfix `.await` from Later work.
- [ ] **Step 2:** CHANGELOG entry under the unreleased heading: "`await e` is now `e.await`; prefix `await` is a parse error with a quick fix."
- [ ] **Step 3:** Findings doc: change finding 5's last line to say the pipe half is done.
- [ ] **Step 4: Commit** (gild repo only; `rug/` is not a repository): `git commit -am "Document postfix .await"`
