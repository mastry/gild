<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gild contributors
-->

# Default Executable Implementation Plan

**Goal:** `gild build` writes `_gild/bin/<package>.mjs`, a launcher that calls the package's `main`, so there is one documented file to run or give to a bundler.

**Architecture:** After a successful build, and while the build lock is still held, `compiler-cli/src/build.rs` asks a new `executable` module to bring `_gild/bin` up to date. The module uses the existing `Built::get_main_function` check to decide whether the package is executable. No compiler-core or configuration change.

**Tech Stack:** Rust (compiler-cli), Node for the integration test.

## Behaviour

For a package called `my_project`, the launcher is:

```js
import { main } from "../dev/javascript/my_project/my_project.mjs";
main();
```

| Case | Result |
|---|---|
| `src/my_project.gild` has a public `main` with no parameters that supports JavaScript | Launcher written |
| No such module, or no suitable `main` | The package is a library: no launcher, no warning |
| The module is in `test/` or `dev/` | No launcher |
| The package had a launcher but is now a library, or was renamed | Old launcher removed |
| The build fails | `_gild/bin` is left as it was |
| `gild check`, `gild docs build`, `gild export` | `_gild/bin` is left as it was |
| `gild run`, `gild test`, `gild dev` | Launcher kept up to date, since they do a full build |
| `gild run --module` with a dependency's module | `_gild/bin` is left as it was: the root package isn't compiled |

## Decisions

- **The path is a public interface.** It has no version or build mode in it, so a later production build can change what the launcher imports without breaking bundler setups.
- **`_gild/bin` belongs to the build.** Anything else in it is deleted. This also handles renamed packages.
- **An unsuitable `main` isn't reported by `gild build`.** A library may have a function called `main`. `gild run` already explains what is wrong.
- **`gild run` keeps its own launcher.** It can run any module, including ones in tests and dependencies, so it can't use this file.

**Not included:** `[[bin]]` entries in `gild.toml`, Worker entrypoints, bundling into one file, and a production build. The launcher still imports the other files in `_gild`, so it can't be copied elsewhere without bundling.

## Global Constraints

- Work on branch `default-executable`. The first commit holds this plan. Don't push.
- New source files carry the SPDX header (`Apache-2.0`, `2026 The Gild contributors`).
- CI uses `RUSTFLAGS="-D warnings"`, clippy and rustfmt.

## Review Focus

1. A second build with nothing changed uses cached modules and must still find `main`. Test in Task 1.
2. Removing `main` must remove the launcher, or bundlers get an import that doesn't exist. Test in Task 1.
3. An unchanged launcher must not be rewritten, or `esbuild --watch` rebuilds each time. Test in Task 1.
4. `gild check` and dependency-only runs must not remove the launcher. Tests in Tasks 1 and 2.
5. The launcher must be written under the build lock, so two builds can't interleave.

---

### Task 1: Write the launcher

**Files:**
- Create: `compiler-cli/src/executable.rs`
- Modify: `compiler-cli/src/lib.rs` (add `mod executable;`)
- Modify: `compiler-cli/src/build.rs` (`main_with_warnings`)
- Modify: `compiler-core/src/paths.rs` (add the path helper)

**Interfaces:**
- `ProjectPaths::build_executables_directory(&self) -> Utf8PathBuf` returns `_gild/bin`.
- `executable::update(paths: &ProjectPaths, built: &Built, mode: Mode, target: Target) -> Result<()>`

- [x] **Step 1: Write failing tests**

In `executable.rs`, build real projects in a `tempfile::tempdir()` through `build::main`, with no dependencies, an empty manifest and `no_print_progress: true`. Cover:

- `main_gets_a_launcher`: checks the exact contents.
- `library_has_no_launcher`: no module named after the package; then one without `main`.
- `unsuitable_main_has_no_launcher`: private; one parameter; a constant called `main`. The build succeeds each time.
- `main_in_test_or_dev_has_no_launcher`: `test/app.gild` and `dev/app.gild`.
- `launcher_survives_a_cached_build`: build twice without changes.
- `unchanged_launcher_is_not_rewritten`: set the file's modification time to a fixed past time, rebuild, and check it is the same.
- `removing_main_removes_the_launcher`
- `renaming_the_package_removes_the_old_launcher`
- `failed_build_keeps_the_launcher`: introduce a type error and rebuild.
- `check_keeps_the_launcher`: build with `Codegen::DepsOnly` after a full build.
- `async_main_gets_a_launcher`

- [x] **Step 2: Run them and confirm they fail**

Run: `cargo test -p gleam-cli executable`

- [x] **Step 3: Implement `executable::update`**

1. Take the package name from `built.root_package.config.name`.
2. The package is executable if `built.get_main_function(&name, target)` is `Ok`, the returned `package` is the root package, and `built.module_interfaces[&name].origin.is_src()`.
3. If it isn't, delete `_gild/bin` and return. `fs::delete_directory` already accepts a missing directory.
4. If it is, delete every entry in `_gild/bin` except `<name>.mjs`. Then write the launcher only if the file is missing or its contents differ.

Build the import path from the mode, as `../{mode}/javascript/{name}/{name}.mjs`, with `/` on every platform.

- [x] **Step 4: Call it from the build**

In `main_with_warnings`, inside the block that holds `_guard`, after `compiler.compile()?`. `options` is moved into `ProjectCompiler::new`, so copy what is needed first (`Options` is `Copy`). Call `update` only when all of these hold:

- `codegen` is `Codegen::All`
- `compile` is `Compile::All`
- `mode` is `Mode::Dev`

The current code binds the result with `let _guard = lock.lock(telemetry);`, which keeps the `Result` and its guard alive to the end of the block. Keep the call inside that block.

- [x] **Step 5: Run the tests, clippy and rustfmt**

Run: `cargo test -p gleam-cli`, `cargo clippy`, `cargo fmt --check`.

- [x] **Step 6: Commit** with the message `Write a launcher for the package's main function`

### Task 2: Test the real command

**Files:**
- Create: `test/default_executable/` with `gild.toml`, `.gitignore`, `src/default_executable.gild` and `test.sh`
- Modify: `.github/workflows/ci.yaml` (beside `test/project_gild`)
- Modify: `Makefile` (`test` goal)

`main` prints a fixed line. Follow `test/external_only_javascript/test.sh` for the command setup.

- [x] **Step 1: Write `test.sh`**

1. Delete `_gild`, run `gild build`, then check that `node _gild/bin/default_executable.mjs` prints the line exactly once.
2. Run `gild check` and check that the launcher still runs.
3. Run `gild run --module` with a dependency's module and check that the launcher still exists.
4. Run the launcher from another directory, to show that its import doesn't depend on the working directory.

- [x] **Step 2: Add it to CI and `make test`, and run it locally**

CI tests the launcher with Node. Bundling isn't in CI, because it would download esbuild.

- [x] **Step 3: Commit** with the message `Test the default executable`

### Task 3: Documentation

**Files:**
- Modify: `README.md` ("Bundling for the browser or a Worker")
- Modify: `docs/annoyances.md` (the bundling entry)
- Modify: `CHANGELOG.md` (Unreleased → Build tool)

- [x] **Step 1: README**

Replace the handwritten `main.mjs` with:

```sh
gild build
npx esbuild _gild/bin/my_project.mjs --bundle --minify --format=esm --outfile=dist/my_project.js
```

Say when the launcher is written, that `_gild/bin` is managed by the build, and that a package without a suitable `main` is a library. Keep the Worker paragraph: Workers still need their own entry file.

- [x] **Step 2: Annoyances**

Cut the bundling entry down to what remains: several entrypoints in one project, Workers, and the need for a separate bundler.

- [x] **Step 3: Changelog**

"`gild build` now writes `_gild/bin/<package>.mjs`, which runs the package's `main` function. Run it directly or give it to a JavaScript bundler. Packages without a suitable `main` don't get one."

- [ ] **Step 4: Check the README commands** in a new project made with `gild new`, and confirm that the bundle prints the greeting. This downloads esbuild, so it may need the user's approval.

- [x] **Step 5: Commit** with the message `Document the default executable`

### Task 4: Final check

- [x] `cargo test --workspace`, with no compiler warnings. Use `CARGO_BUILD_JOBS=2` in the
  development container: a full rebuild with `RUSTFLAGS` set and no job limit
  made it unresponsive.
- [x] `cargo clippy` and `cargo fmt --check`
- [x] `make test`
- [ ] Ask before merging into `main`.
