// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2022 The Gleam contributors

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use camino::{Utf8Path, Utf8PathBuf};
use ecow::{EcoString, eco_format};

use crate::{
    Error, Result,
    io::{DirWalker, FileSystemReader, FileSystemWriter},
    paths::{ProjectPaths, is_source_extension},
};

pub(crate) struct NativeFileCopier<'a, IO> {
    io: IO,
    paths: ProjectPaths,
    destination_dir: &'a Utf8Path,
    seen_native_files: HashSet<Utf8PathBuf>,
    seen_modules: HashMap<EcoString, Utf8PathBuf>,
}

impl<'a, IO> NativeFileCopier<'a, IO>
where
    IO: FileSystemReader + FileSystemWriter + Clone,
{
    pub(crate) fn new(io: IO, root: &'a Utf8Path, out: &'a Utf8Path) -> Self {
        Self {
            io,
            paths: ProjectPaths::new(root.into()),
            destination_dir: out,
            seen_native_files: HashSet::new(),
            seen_modules: HashMap::new(),
        }
    }

    /// Copy native files from the given directory to the build directory.
    ///
    /// Errors if any duplicate files are found.
    ///
    pub fn run(mut self) -> Result<()> {
        self.io.mkdir(self.destination_dir)?;

        let src = self.paths.src_directory();
        self.copy_files(&src)?;

        let test = self.paths.test_directory();
        if self.io.is_directory(&test) {
            self.copy_files(&test)?;
        }

        let dev = self.paths.dev_directory();
        if self.io.is_directory(&dev) {
            self.copy_files(&dev)?;
        }

        Ok(())
    }

    fn copy_files(&mut self, src_root: &Utf8Path) -> Result<()> {
        let mut dir_walker = DirWalker::new(src_root.to_path_buf());
        while let Some(path) = dir_walker.next_file(&self.io)? {
            self.copy(path, src_root)?;
        }
        Ok(())
    }

    fn copy(&mut self, file: Utf8PathBuf, src_root: &Utf8Path) -> Result<()> {
        let extension = file.extension().unwrap_or_default();

        let relative_path = file
            .strip_prefix(src_root)
            .expect("copy_native_files strip prefix")
            .to_path_buf();

        // No need to run duplicate native file checks for source files, but we
        // still need to check for conflicting `.gild`/`.gleam` and `.mjs`
        // files, so we add a special case for them.
        if is_source_extension(extension) {
            self.check_for_conflicting_javascript_modules(&relative_path)?;
            return Ok(());
        }

        // Skip unknown file formats that are not supported native files
        if !crate::io::is_native_file_extension(extension) {
            return Ok(());
        }

        let destination = self.destination_dir.join(&relative_path);

        // Check that this native file was not already copied
        self.check_for_duplicate(&relative_path)?;

        // Check for JavaScript modules conflicting between each other within
        // the same relative path. We need to do this as source files can
        // also cause a conflict, despite not being native files, as they are
        // compiled to `.mjs`.
        self.check_for_conflicting_javascript_modules(&relative_path)?;

        // If the source file's mtime is older than the destination file's mtime
        // then it has not changed and as such does not need to be copied.
        if self.io.is_file(&destination)
            && self.io.modification_time(&file)? <= self.io.modification_time(&destination)?
        {
            tracing::debug!(?file, "skipping_unchanged_native_file_unchanged");
            return Ok(());
        }

        tracing::debug!(?file, "copying_native_file");

        // Ensure destination exists (subdir might not exist yet in the output)
        if let Some(parent) = destination.parent() {
            self.io.mkdir(parent)?;
        }

        // `#gild/...` imports become paths relative to the copied file, so
        // they work at any directory depth without a package.json in the
        // build directory.
        match self.io.read(&file) {
            Ok(text) if text.contains("#gild/") => {
                let depth = relative_path.components().count() - 1;
                self.io
                    .write(&destination, &rewrite_gild_imports(&text, depth))?;
            }
            Ok(_) | Err(_) => self.io.copy(&file, &destination)?,
        }
        Ok(())
    }

    fn check_for_duplicate(&mut self, relative_path: &Utf8PathBuf) -> Result<(), Error> {
        if !self.seen_native_files.insert(relative_path.clone()) {
            return Err(Error::DuplicateSourceFile {
                file: relative_path.to_string(),
            });
        }
        Ok(())
    }

    /// Gleam files are compiled to `.mjs` files, which must not conflict with
    /// an FFI `.mjs` file with the same name, so we check for this case here.
    fn check_for_conflicting_javascript_modules(
        &mut self,
        relative_path: &Utf8PathBuf,
    ) -> Result<(), Error> {
        let mjs_path = match relative_path.extension() {
            Some(extension) if is_source_extension(extension) => {
                eco_format!("{}", relative_path.with_extension("mjs"))
            }
            Some("mjs") => eco_format!("{}", relative_path),
            _ => return Ok(()),
        };

        // Insert the full relative `.mjs` path in `seen_modules` as there is
        // no conflict if two `.mjs` files have the same name but are in
        // different subpaths, unlike Erlang files.
        let existing = self.seen_modules.insert(mjs_path, relative_path.clone());

        // If there was no already existing one then there's no problem.
        let Some(existing) = existing else {
            return Ok(());
        };

        let is_source_file = |path: &Utf8PathBuf| path.extension().is_some_and(is_source_extension);
        let existing_is_gleam = is_source_file(&existing);
        if existing_is_gleam || is_source_file(relative_path) {
            let (gleam_file, native_file) = if existing_is_gleam {
                (&existing, relative_path)
            } else {
                (relative_path, &existing)
            };
            return Err(Error::ClashingGleamModuleAndNativeFileName {
                module: eco_format!("{}", gleam_file.with_extension("")),
                gleam_file: gleam_file.clone(),
                native_file: native_file.clone(),
            });
        }

        // The only way for two `.mjs` files to clash is by having
        // the exact same path.
        assert_eq!(&existing, relative_path);
        Err(Error::DuplicateSourceFile {
            file: existing.to_string(),
        })
    }
}

/// Replaces the `#gild/prelude` and `#gild/option` specifiers in a JavaScript
/// file `depth` directories below its package's build directory. The prelude
/// is the package's own `gleam.mjs`, which re-exports it. `gleam/option` is
/// in the sibling `gleam_stdlib` package, as compiled modules import it.
fn rewrite_gild_imports(text: &str, depth: usize) -> String {
    let up = "../".repeat(depth);
    let prelude = if depth == 0 {
        "./gleam.mjs".to_string()
    } else {
        format!("{up}gleam.mjs")
    };
    let option = format!("{up}../gleam_stdlib/gleam/option.mjs");
    let mut text = text.to_string();
    for (specifier, path) in [("#gild/prelude", &prelude), ("#gild/option", &option)] {
        for quote in ['"', '\'', '`'] {
            text = text.replace(
                &format!("{quote}{specifier}{quote}"),
                &format!("{quote}{path}{quote}"),
            );
        }
    }
    text
}
