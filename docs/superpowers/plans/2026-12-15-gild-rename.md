<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gleam contributors
-->

# Rename to Gild Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the compiler as `gild`: `.gild` sources, `gild.toml`, its own version, no publishing, while every Gleam package on Hex still builds.

**Architecture:** User-visible names change. Internal names stay (crate names, `gleam_core`, the `gleam` prelude module, `gleam.mjs`, `_gleam_artefacts`). Two helpers in `compiler-core/src/paths.rs` decide "is this a source file" and "which config file does this directory use", and every place that hard-codes `"gleam"`/`"gleam.toml"` goes through them.

**Tech Stack:** Rust workspace (compiler-core, compiler-cli, language-server, gleam-bin), insta snapshots, bundled packages in `stdlib/` embedded by `compiler-cli/build.rs`.

**Spec:** `/Users/jeffmastry/rug/DESIGN.md`, decision D12 (and D11 for bundling).

## Global Constraints

- Binary name `gild`. Source extension `gild`; `gleam` still accepted. Config `gild.toml`; `gleam.toml` still accepted.
- `GILD_VERSION` = `0.1.0` (Cargo package version of gleam-bin/compiler crates). `GLEAM_COMPAT_VERSION` = `"1.19.2"`.
- A `gleam = "<range>"` requirement is checked against `GLEAM_COMPAT_VERSION`; a `gild = "<range>"` requirement against `GILD_VERSION`.
- Env vars: `GILD_LOG`, `GILD_LOG_NOCOLOUR`, `GILD_CACERTS_PATH` (no `GLEAM_*` fallback; there are no users yet). Global cache dir name `gild`.
- Bundled gleeunit = upstream 1.11.0 plus the discovery change. `rscript_stdlib` → `gild_stdlib`, modules `rscript/*` → `gild/*`.
- Unchanged: prelude file `gleam.mjs`, `gleam` prelude module, `gleam/*` paths, `manifest.toml`, `_gleam_artefacts`, Rust crate names.
- Bump `CACHE_FORMAT` in `compiler-core/src/build/project_compiler.rs` once, in Task 1 (source paths in metadata can now end in `.gild`).
- Branching: one short-lived branch per task (`phase-10a-…`), merged into main locally once the full suite passes, including `RUSTFLAGS="-D warnings" cargo test` and the CI integration projects under `test/` (project_javascript, project_path_deps, project_git_deps, and the `gild new` generation step).

## Review Focus

1. A path or git dependency that has `gild.toml` and `.gild` files builds as a dependency (Task 2 test `path_dependency_with_gild_toml`).
2. A directory holding both `gild.toml` and `gleam.toml` fails with an error naming both files, from the CLI and from the language server (Task 2 tests).
3. A Hex dependency declaring `gleam = ">= 1.20.0"` fails with a message that says Gild supports Gleam 1.19.2, not "you are running 0.1.0" (Task 3 test `gleam_requirement_checked_against_compat_version`).
4. Opening a `.gild` file in the language server gives diagnostics, hover and go-to-definition into a `.gleam` dependency module (Task 1 LSP test).
5. A project last built by rscript (build dir and manifest locking `rscript_stdlib`) rebuilds cleanly and relocks to `gild_stdlib` without manual cleanup (Task 6 test `manifest_with_rscript_stdlib_relocks`).

---

### Task 1: `.gild` source files (branch `phase-10a-source-extension`)

**Files:**
- Modify: `compiler-core/src/paths.rs` (helpers), `compiler-core/src/build/package_loader.rs:450-465`, `compiler-core/src/build/native_file_copier.rs:82,139,154-155`, `compiler-core/src/build/package_compiler.rs:351`, `compiler-core/src/docs/source_links.rs`, `compiler-cli/src/format.rs`, `language-server/src/router.rs:164`, `language-server/src/engine.rs:1640`, `compiler-benches/benches/common.rs:21`, `compiler-core/src/build/project_compiler.rs` (`CACHE_FORMAT`)
- Test: `compiler-core/src/build/package_loader/tests.rs`, `compiler-core/src/build/native_file_copier/tests.rs`, `language-server/src/tests/` (new `gild_files.rs`)

**Interfaces:**
- Produces: `pub const SOURCE_EXTENSIONS: [&str; 2] = ["gild", "gleam"];` and `pub fn is_source_extension(extension: &str) -> bool` in `compiler-core/src/paths.rs`. New files created by tooling (LSP "create module", `gild new`) use `SOURCE_EXTENSIONS[0]`.

- [ ] **Step 1: Write failing tests**
  - `package_loader`: `loads_gild_source_files` (src has `one.gild`, `two.gleam`; both modules load), `gild_and_gleam_with_same_module_name` (`x.gild` + `x.gleam` → `Error::DuplicateModule` whose two origins show both paths).
  - `native_file_copier`: `mjs_conflicting_with_gild_module` (`x.gild` + `x.mjs` → the same conflict error as `.gleam` today).
  - LSP `gild_files.rs`: hover over a value in a `.gild` module; go-to-definition from a `.gild` module into a `.gleam` dependency module; diagnostics published for a type error in a `.gild` file.
  - Formatter: `gild format src` rewrites `.gild` and `.gleam` files; `--stdin` unchanged.
- [ ] **Step 2: Run, confirm they fail** — `cargo test -p gleam-core package_loader native_file_copier` and `cargo test -p gleam-language-server gild_files`: the new tests fail (modules not found / not a module).
- [ ] **Step 3: Implement** — `files_with_extension` callers iterate `SOURCE_EXTENSIONS`; `is_gleam_path` accepts either extension; `package_compiler.rs:351` keeps the source file's own extension; `source_links.rs` links to the real file name; router/engine use `is_source_extension`. Bump `CACHE_FORMAT`.
- [ ] **Step 4: Run** — new tests pass; `cargo insta test --workspace` shows no unexpected snapshot changes.
- [ ] **Step 5: Commit** — `Read .gild source files alongside .gleam`

### Task 2: `gild.toml` (branch `phase-10b-config-file`)

**Files:**
- Modify: `compiler-core/src/paths.rs:37-38,87,143-150`, `compiler-core/src/error.rs` (new variant), `compiler-cli/src/config.rs:21-62`, `compiler-cli/src/fs.rs`, `compiler-cli/src/dependencies.rs`, `compiler-cli/src/add.rs`, `compiler-cli/src/remove.rs`, `compiler-cli/src/fix.rs:64`, `compiler-core/src/build/project_compiler.rs`, `compiler-core/src/docs.rs`, `language-server/src/router.rs:28-120`
- Test: `compiler-cli/src/dependencies/tests.rs`, `compiler-core/src/paths/tests.rs` (or the existing tests module), `language-server/src/tests/` (router), `test-project-compiler` case `gild_toml_project`

**Interfaces:**
- Produces: `pub fn package_config_path(io: &impl FileSystemReader, directory: &Utf8Path) -> Result<Utf8PathBuf, Error>` in `compiler-core/src/paths.rs`: returns `directory/gild.toml` if only it exists, `directory/gleam.toml` if only it exists, `Error::AmbiguousPackageConfig { directory }` if both, `directory/gild.toml` if neither (callers keep their existing "missing config" errors). `ProjectPaths::root_config` and the dependency-config path methods become callers of it and take `io`.
- `Error::AmbiguousPackageConfig { directory: Utf8PathBuf }` — message: "Both gild.toml and gleam.toml found in {directory}. Keep one of them."

- [ ] **Step 1: Write failing tests**
  - `package_config_path`: four cases (only gild, only gleam, both → error, neither → gild path).
  - `root_project_with_gild_toml` builds; `root_project_with_both_configs` fails with `AmbiguousPackageConfig`.
  - `path_dependency_with_gild_toml` (dependency directory has `gild.toml` + `src/dep.gild`; root imports it).
  - `gild add`/`gild remove`/`gild fix` edit `gild.toml` when that is the project's file, and `gleam.toml` otherwise (one test each for `add`).
  - LSP router: a `.gild` file under a `gild.toml` project resolves to that project; a directory with both files reports the ambiguity as a diagnostic rather than panicking; editing `gild.toml` triggers the same rebuild as editing `gleam.toml` today.
- [ ] **Step 2: Run, confirm they fail.**
- [ ] **Step 3: Implement** — replace every literal `"gleam.toml"` path join outside tests and fixtures with `package_config_path`. The dependency fingerprint path keeps its current name.
- [ ] **Step 4: Run full suite.**
- [ ] **Step 5: Commit** — `Read gild.toml, keep accepting gleam.toml`

### Task 3: Gild version and Gleam-compat version (branch `phase-10c-version`)

**Files:**
- Modify: `compiler-core/src/version.rs`, `compiler-core/src/config.rs:120-180`, every `Cargo.toml` with `version = "1.19.2"` → `0.1.0`, `compiler-cli/src/dependencies.rs` (requirement check), `compiler-core/src/error.rs` (version mismatch messages), `compiler-cli/src/fix.rs`
- Test: `compiler-core/src/config/tests.rs`, `compiler-cli/src/dependencies/tests.rs`

**Interfaces:**
- Produces in `compiler-core/src/version.rs`: `pub const GILD_VERSION: &str = env!("CARGO_PKG_VERSION");` (replaces `COMPILER_VERSION`; rename all uses) and `pub const GLEAM_COMPAT_VERSION: &str = "1.19.2";`.
- `PackageConfig` gains `gild_version: Option<GildVersion>` read from the `gild` key, same (de)serialisation as `gleam_version`.

- [ ] **Step 1: Write failing tests**
  - `gleam_requirement_checked_against_compat_version`: root `gleam = ">= 1.19.0"` passes; dependency `gleam = ">= 1.20.0"` fails and the error text contains `Gleam 1.19.2` and `Gild 0.1.0`.
  - `gild_requirement_checked_against_gild_version`: `gild = ">= 0.2.0"` fails, `gild = ">= 0.1.0"` passes.
  - `gild --version` prints `gild 0.1.0` (CLI snapshot in `compiler-cli/src/lib.rs` tests).
  - Config round-trip keeps the `gild` key.
- [ ] **Step 2: Run, confirm they fail.**
- [ ] **Step 3: Implement.** `gild fix` keeps writing the `gleam` key (its minimum is a Gleam feature version).
- [ ] **Step 4: Run full suite** (expect snapshot churn where the version is printed; review each).
- [ ] **Step 5: Commit** — `Version Gild separately from the Gleam version it matches`

### Task 4: Binary, CLI text, env vars, cache dir (branch `phase-10d-cli-name`)

**Files:**
- Modify: `gleam-bin/Cargo.toml` (`[[bin]] name = "gild"`), `compiler-cli/src/lib.rs:138` (clap `name = "gild"`, help/about text), all `` `gleam <command>` `` hints in `compiler-core/src/error.rs`, `compiler-core/src/warning.rs`, `compiler-cli/src/**`, `language-server/src/**`; env var reads (`GLEAM_LOG`, `GLEAM_LOG_NOCOLOUR`, `GLEAM_CACERTS_PATH`); `compiler-core/src/paths.rs:174-193` (`default_global_gleam_cache` → `default_global_cache`, dir `gild`); language-server server name in its initialize response; `compiler-core/templates/documentation_layout.html` visible branding (keep `gleamConfig`/`Gleam.` JS identifiers and the `gleam_version` cache-bust variable, which now holds `GILD_VERSION`)
- Test: existing snapshots; `paths.rs` test at line 193

- [ ] **Step 1: Update the tests that pin names** — `paths.rs` cache-dir test expects `gild`; CLI help snapshot expects `gild`.
- [ ] **Step 2: Run, confirm they fail.**
- [ ] **Step 3: Implement.** Find hints with `git grep -n '\`gleam ' -- '*.rs'`. Leave text that means the Gleam language or the `gleam` module (e.g. `gleam/list`) alone.
- [ ] **Step 4: Run full suite; review every snapshot diff** — each should be a `gleam` → `gild` command or name change only.
- [ ] **Step 5: Commit** — `Name the binary gild`

### Task 5: Remove publishing (branch `phase-10e-no-publish`)

**Files:**
- Delete: `compiler-cli/src/publish.rs`, `compiler-cli/src/owner.rs`, the write half of `compiler-cli/src/hex.rs` (retire, unretire, revert, authenticate, owner, transfer) and their snapshots
- Modify: `compiler-cli/src/lib.rs` (remove `Command::Publish`, `Command::Hex`, `Docs::Publish`/`Docs::Remove`, `ExportTarget::HexTarball`), `compiler-cli/src/docs.rs`, `compiler-cli/src/export.rs`, `hexpm` crate only if items become unused (CI fails on warnings)

- [ ] **Step 1: Test** — CLI parse test: `gild publish`, `gild hex retire`, `gild docs publish`, `gild export hex-tarball` are all rejected as unknown subcommands.
- [ ] **Step 2: Run, confirm it fails.**
- [ ] **Step 3: Remove the code.** Dependency download from Hex (`gild deps download`, `update`, `add`) must still work.
- [ ] **Step 4: Run full suite** plus `test/project_git_deps` and `test/project_javascript` (they download from Hex).
- [ ] **Step 5: Commit** — `Remove publishing commands`

### Task 6: Bundled packages: gild_stdlib and gleeunit (branch `phase-10f-bundle`)

**Files:**
- Move: `stdlib/rscript_stdlib` → `stdlib/gild_stdlib`; `src/rscript/*` → `src/gild/*`; its config file → `gild.toml`, name `gild_stdlib`, version `0.3.0`
- Create: `stdlib/gleeunit/` from upstream gleeunit 1.11.0 (Hex tarball), with `src/gleeunit_ffi.mjs` changed: `gleamFiles` yields paths ending `.gild` or `.gleam`, the JS path replaces either extension with `.mjs`, and the package name is read from `gild.toml` if present, else `gleam.toml`
- Modify: `stdlib/README.md` (provenance and the exact gleeunit diff), `compiler-cli/build.rs`, `compiler-cli/src/bundled.rs` (stale-lock handling), every reference to `rscript_stdlib` / `rscript/` in code, tests and DESIGN.md
- Test: `compiler-cli/src/dependencies/tests.rs`, new integration project `test/project_gild` (see Task 7)

- [ ] **Step 1: Write failing tests**
  - `gleeunit_requirement_uses_bundled_copy`: `gleeunit = ">= 1.0.0 and < 2.0.0"` resolves to bundled 1.11.0; `gleeunit = ">= 2.0.0"` fails with the bundled-package hint.
  - `manifest_with_rscript_stdlib_relocks`: an old manifest locking `rscript_stdlib` as bundled is dropped and relocked without error.
  - `gild_stdlib` tests (moved from rscript_stdlib) pass under `gild test` on Node, Deno and Bun.
- [ ] **Step 2: Run, confirm they fail.**
- [ ] **Step 3: Implement.** Rebuild the compiler after editing `stdlib/` (it is embedded at cargo build time).
- [ ] **Step 4: Run full suite** and the fetch tests against the local server on all three runtimes.
- [ ] **Step 5: Commit** — `Bundle gild_stdlib and a gleeunit that finds .gild tests`

### Task 7: `gild new`, CI, docs (branch `phase-10g-new-and-docs`)

**Files:**
- Modify: `compiler-cli/src/new.rs` (writes `gild.toml`, `src/<name>.gild`, `test/<name>_test.gild`; README text says `gild`; reserved-name check adds `gild`), `compiler-cli/src/new/tests.rs` and snapshots, `.github/workflows/ci.yaml` (build/install the `gild` binary, every `gleam <cmd>` → `gild <cmd>`), `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md` (one entry for the rename), `RELEASE.md`, `/Users/jeffmastry/rug/DESIGN.md` (title, phase 10 status, `rscript` mentions)
- Create: `test/project_gild/` (gild.toml, a `.gild` module that imports a `.gleam` module and a Hex package, a `.gild` test), and a CI step that runs `gild test` in it
- Keep: existing `test/*` fixtures with `gleam.toml`/`.gleam`; they are now the compatibility tests

- [ ] **Step 1: Update `new` tests** — generated tree contains `gild.toml`, `src/my_project.gild`, `test/my_project_test.gild`; `gild new gild` is rejected like `gleam new gleam`.
- [ ] **Step 2: Run, confirm they fail.**
- [ ] **Step 3: Implement**, including the CI "Test project generation" step: `gild new lib_project && cd lib_project && gild run && gild test` (the test step must report `1 passed`, which proves gleeunit found the `.gild` test).
- [ ] **Step 4: Run locally** — full suite, then every CI integration step by hand with the built `gild` binary.
- [ ] **Step 5: Commit, merge, push** — `gild new writes a Gild project`; push main and check CI.

### Not in this plan (needs the user)

- Rename the GitHub repository `mastry/rscript` → `gild` and the local directory.
- Register gild-lang.dev and guild-lang.dev (redirect).
- Editor support: no editor extension lives in this repo; editors will need `.gild` mapped to the language server.
