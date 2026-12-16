<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2026 The Gleam contributors
-->

# Gild Build Folder Rename Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Gild writes all project build state to `_gild/` instead of `build/`, and names its lock files `gild-*.lock`, so Gild and Gleam tooling (CLI or language server) never share build state in the same project folder.

**Architecture:** The project build folder is defined once, in `ProjectPaths::build_directory()` (`compiler-core/src/paths.rs:102`). Every other build path (`dev/`, `prod/`, `lsp/`, `packages/`, `git/`, docs, hex tarballs, `gild clean`) derives from it, so moving the folder means changing that function, the source-walk check in `compiler-cli/src/fs.rs` that matches the folder by name, and the `gild new` `.gitignore`. Everything else is tests, fixtures and repo scripts that hard-code `build/`.

**Tech Stack:** Rust workspace (`compiler-core`, `compiler-cli`, `language-server`, `test-project-compiler`, `test-commands`), insta snapshots, shell/Makefile integration tests in `test/`, GitHub Actions CI.

**Spec:** No separate spec document. The decisions below come from the conversation on 2026-12-16 and are listed in full under Global Constraints.

## Global Constraints

- Build folder name: `_gild`, flat. Output goes to `_gild/dev/javascript/...`, `_gild/prod/...`, `_gild/lsp/...`, `_gild/packages/...`, `_gild/git/...`, `_gild/dev/docs/...`. There is no `_gild/build/` level.
- Lock files: `gild-{mode}-{target}.lock` in `_gild/` (e.g. `gild-lsp-javascript.lock`) and `gild.lock` in `_gild/packages/`.
- `gild clean` deletes `_gild/` only. Gild never reads, writes or deletes an existing `build/` folder: it may belong to Gleam tooling.
- `gild new` writes a `.gitignore` containing `/_gild`.
- The source-file walk keeps skipping a nested project's `build/` folder (nested Gleam projects) and also skips `_gild/`.
- Do not rename `_gleam_artefacts`, crate names, or anything outside the project build folder. `compiler-wasm`'s in-memory `/build/{module}.mjs` path is unrelated and stays.
- No migration code. The CHANGELOG tells users to add `/_gild` to `.gitignore` and that they may delete an old `build/`.

## Review Focus

1. **Existing project with an old `build/` folder:** `gild build` must not touch it and `gild clean` must not delete it. Covered by the clean test in Task 1.
2. **Nested Gleam project inside `src/`** whose `build/` contains `.gleam` files: those files must still be excluded from the walk. Covered by keeping the existing `exclude_build_dir` test unchanged in Task 1.
3. **Nested Gild project inside `src/`** with `_gild/` output: must be excluded. Covered by the new `exclude_gild_dir` test in Task 1.
4. **A `_gild` folder with no project file beside it** (someone's own module folder named `_gild`): its files must still count as source. Covered by `exclude_gild_dir` in Task 1.
5. **Language server on Windows:** the go-to-definition tests hard-code `C:\build\packages\...` paths that must change with the Unix ones. Covered in Task 1, Step 6.

---

### Task 1: Move the build folder to `_gild` and rename the locks

**Files:**
- Modify: `compiler-core/src/paths.rs` (add constant near line 13, `build_directory()` at line 102, tests module at line 258)
- Modify: `compiler-cli/src/build_lock.rs:29,39` and its tests
- Modify: `compiler-cli/src/fs.rs:406-416` (`is_gleam_build_dir`) and the doc comment at line 425
- Modify: `compiler-cli/src/fs/tests.rs` (add a test after `exclude_build_dir`)
- Modify: `compiler-cli/src/new.rs:65` (`.gitignore` contents)
- Modify: `compiler-cli/src/bundled.rs:12` and `compiler-cli/src/dependencies.rs:618,1181,1454` (comments only: `build/packages` → `_gild/packages`)
- Modify: `compiler-cli/src/lib.rs:849` (`clean`) only if the clean test shows it needs it. It should not.
- Modify tests that hard-code the path: `compiler-cli/src/config.rs:121,142`, `compiler-cli/src/dependencies/tests.rs:1319,1400,2988`, `language-server/src/tests/definition.rs` (every `build\packages` / `/build/packages` literal), `test-commands/src/tests.rs:106`
- Regenerate snapshots: 15 in `test-project-compiler/src/snapshots/`, 7 in `language-server/src/tests/snapshots/` (the files that contain `build/dev`, `build/prod`, `build/lsp` or `build/packages`)
- Modify: `CHANGELOG.md` (`### Build tool` section, line 115)

**Interfaces:**
- Produces: `pub const BUILD_DIRECTORY_NAME: &str = "_gild";` in `gleam_core::paths`. `ProjectPaths::build_directory()` returns `root.join(BUILD_DIRECTORY_NAME)`. Task 2 relies on the on-disk layout `_gild/dev/javascript/<package>/...` and `_gild/packages/<name>/...`.

- [ ] **Step 1: Write the failing tests**

In `compiler-core/src/paths.rs` `mod tests`:

```rust
#[test]
fn build_directory_is_gild() {
    let paths = ProjectPaths::new(Utf8PathBuf::from("/app"));
    assert_eq!(paths.build_directory(), Utf8PathBuf::from("/app/_gild"));
    assert_eq!(
        paths.build_packages_directory(),
        Utf8PathBuf::from("/app/_gild/packages")
    );
    assert_eq!(
        paths.build_directory_for_package(Mode::Dev, Target::JavaScript, "app"),
        Utf8PathBuf::from("/app/_gild/dev/javascript/app")
    );
}
```

In `compiler-cli/src/build_lock.rs`, next to the existing lock tests:

`lock_file_names` uses a `tempfile::tempdir()` root, because `new_target` and `new_packages` call `mkdir`. With `paths = ProjectPaths::new(root)`, assert:
- `BuildLock::new_target(&paths, Mode::Lsp, Target::JavaScript).unwrap().lock_path()` == `root.join("_gild/gild-lsp-javascript.lock")`
- `BuildLock::new_packages(&paths).unwrap().lock_path()` == `root.join("_gild/packages/gild.lock")`

In `compiler-cli/src/fs/tests.rs`, add `exclude_gild_dir`, with the same shape as `exclude_build_dir`:

```
a/gild.toml
a/_gild/f.gleam     # excluded
b/_gild/f.gleam     # included: no project file beside it
```

Assert `super::gleam_files(path).collect::<Vec<_>>() == vec![<b/_gild/f.gleam>]`. Leave `exclude_build_dir` as it is. It must keep passing (Review Focus 2).

Add `clean_removes_only_gild_dir` to `mod tests` in `compiler-cli/src/lib.rs` (line 700). Use a tempdir root containing `_gild/dev/x` and `build/dev/x`. After `clean(&ProjectPaths::new(root))`, `_gild` must not exist and `build/dev/x` must still exist.

- [ ] **Step 2: Run the new tests to verify they fail**

Run: `cargo test -q -p gleam-core build_directory_is_gild`, then `cargo test -q -p gleam-cli -- lock_file_names exclude_gild_dir clean_removes_only_gild_dir`
Expected: `build_directory_is_gild`, `lock_file_names` and the clean test FAIL on `build` vs `_gild`. `exclude_gild_dir` FAILS because `a/_gild/f.gleam` is included.

- [ ] **Step 3: Implement**

- `paths.rs`: add `BUILD_DIRECTORY_NAME` with a doc comment ("Gild's per-project build folder. Not `build`, so Gleam tooling in the same folder never shares build state."). Make `build_directory()` use it.
- `build_lock.rs`: `format!("gild-{mode}-{target}.lock")` and `"gild.lock"`.
- `fs.rs`: rename `is_gleam_build_dir` to `is_build_dir`. It returns true for a directory named `BUILD_DIRECTORY_NAME` **or** `"build"` whose parent has a project file. Update both call sites and the `gleam_files` doc comment ("except for those in `_gild/` or a nested Gleam project's `build/`").
- `new.rs`: `.gitignore` contents become `"/_gild\n"`.
- Update the comments in `bundled.rs` and `dependencies.rs`.

- [ ] **Step 4: Run the new tests to verify they pass**

Run the same command as Step 2. Expected: all PASS, and `exclude_build_dir` still passes.

- [ ] **Step 5: Update the hard-coded paths in existing tests**

- `compiler-cli/src/config.rs:121,142`: `/app/_gild/packages/the_package`.
- `compiler-cli/src/dependencies/tests.rs:1319,1400,2988`: use `paths.build_packages_directory()` rather than a new literal, so the tests follow the constant.
- `test-commands/src/tests.rs:106`: use `ProjectPaths::new(working_directory.clone()).build_directory()`, or `join(BUILD_DIRECTORY_NAME)`.
- `language-server/src/tests/definition.rs`: replace every `r"\\?\C:\build\packages\..."` with `r"\\?\C:\_gild\packages\..."` and every `"/build/packages/..."` with `"/_gild/packages/..."` (Review Focus 5).

- [ ] **Step 6: Regenerate snapshots and review the diff**

Run: `INSTA_UPDATE=always cargo test -q -p test-project-compiler -p gleam-language-server`, then `INSTA_UPDATE=no cargo test -q -p test-project-compiler -p gleam-language-server`
Expected: the second run passes. `git diff --stat -- '*.snap'` lists only the 22 files above. In every hunk, the only change is `build/` → `_gild/` in a path, plus re-wrapping if a line got longer. Reject any other change.

- [ ] **Step 7: Full workspace test run**

Run: `cargo test -q --workspace`
Expected: PASS. Then `grep -rnE '"build"|build/(dev|prod|lsp|packages)' --include=*.rs compiler-core/src compiler-cli/src language-server/src` shows only the `"build"` in `is_build_dir` and the unrelated `compiler-core/src/docs/tests.rs:71` and `package_interface/tests.rs:162` (semver build metadata).

- [ ] **Step 8: CHANGELOG entry**

Add this as the first bullet under `### Build tool` in `CHANGELOG.md`:

```markdown
- Build output now goes in `_gild/` instead of `build/`, and lock files are
  named `gild-*.lock`, so Gild and Gleam tooling can work in the same folder
  without sharing build state. Add `/_gild` to your `.gitignore`. Gild no
  longer reads or cleans `build/`; delete it if Gleam doesn't use it.
```

- [ ] **Step 9: Commit**

```bash
git add -A compiler-core compiler-cli language-server test-project-compiler test-commands CHANGELOG.md
git commit -m "Write build output to _gild/ and name lock files gild-*.lock"
```

### Task 2: Update repo scripts, fixtures and CI

**Files:**
- Modify: `test/subdir_ffi/Makefile:6`, `test/language/Makefile:6`, `test/typescript_declarations/Makefile:3` (`rm -rf build` → `rm -rf _gild`)
- Modify: `test/project_git_deps_path/test.sh:88-145` (`build/packages/` → `_gild/packages/`, in the paths and in the echoed messages)
- Modify: `test/typescript_declarations/main.ts:4-6`, `test/typescript_declarations/typescript_is_overload.ts:10` (`./build/dev/...` → `./_gild/dev/...`)
- Modify: `test/language/test/language/build_files_test.gleam:8` (`./build/dev/...` → `./_gild/dev/...`). Leave the `@target(erlang)` variant alone. Removing Erlang leftovers is out of scope.
- Modify: `.github/workflows/ci.yaml:239-263` (`build/dev/` → `_gild/dev/`)
- Modify: every `.gitignore` in the repo that has a `build` or `/build` line (23 files: `git grep -lx -e build -e /build -- '*.gitignore'`). Add a matching `_gild` / `/_gild` line on the next line, with the same anchoring. Keep the `build` line, because some of these projects are also built with Gleam.

**Interfaces:**
- Consumes: the `_gild/` layout from Task 1.

- [ ] **Step 1: Make the edits listed above**

- [ ] **Step 2: Check nothing still points at the old folder**

Run: `git grep -nE '(^|[^_a-z])build/(dev|prod|lsp|packages)' -- ':!*.snap' ':!*.rs' ':!docs/superpowers' ':!CHANGELOG.md'`
Expected: no output.

- [ ] **Step 3: Run the affected integration tests**

Run: `make -C test/language`, `make -C test/typescript_declarations`, `make -C test/subdir_ffi`, `cd test/project_git_deps_path && ./test.sh`. Use each directory's existing entry point if it differs: check its Makefile or how `ci.yaml` invokes it.
Expected: each passes, and afterwards `git status --short test/` shows no untracked `_gild/` folders.

- [ ] **Step 4: Commit**

```bash
git add -A test .github $(git ls-files '*.gitignore' '.gitignore')
git commit -m "Point integration tests, CI and gitignores at _gild/"
```
