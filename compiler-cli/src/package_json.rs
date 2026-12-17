// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Adds the `#gild/prelude` and `#gild/option` imports to the project's own
//! package.json, so editors resolve them in FFI files under `src/`. The build
//! copies FFI files with these names rewritten to relative paths, so runtimes
//! and bundlers don't need them.

use camino::Utf8Path;
use gleam_core::diagnostic::{Diagnostic, Level};
use serde_json::{Map, Value};

/// The entries, pointing at the development build. The prelude and
/// `gleam/option` are the same in every build mode.
const ENTRIES: [(&str, &str); 2] = [
    ("#gild/prelude", "./_gild/dev/javascript/prelude.mjs"),
    (
        "#gild/option",
        "./_gild/dev/javascript/gleam_stdlib/gleam/option.mjs",
    ),
];

#[derive(Debug)]
pub enum ImportsUpdate {
    /// The file is missing or already has the entries.
    Unchanged,
    /// The new contents of the file.
    Write(String),
    /// The file gives another value for `key`; it is left as it is.
    Conflict { key: &'static str, existing: String },
}

/// What to do to a package.json with contents `existing` (`None` if there is
/// no file) so that it has the `#gild/...` imports. Other keys and entries
/// keep their order. Gild doesn't create a package.json.
pub fn add_gild_imports(existing: Option<&str>) -> Result<ImportsUpdate, serde_json::Error> {
    let Some(existing) = existing else {
        return Ok(ImportsUpdate::Unchanged);
    };
    let mut document: Map<String, Value> = serde_json::from_str(existing)?;

    let imports = document
        .entry("imports")
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(imports) = imports else {
        return Ok(ImportsUpdate::Conflict {
            key: "imports",
            existing: imports.to_string(),
        });
    };

    let mut changed = false;
    for (key, path) in ENTRIES {
        match imports.get(key) {
            Some(Value::String(value)) if value == path => (),
            Some(other) => {
                return Ok(ImportsUpdate::Conflict {
                    key,
                    existing: other.to_string(),
                });
            }
            None => {
                let _ = imports.insert(key.into(), Value::String(path.into()));
                changed = true;
            }
        }
    }

    if !changed {
        return Ok(ImportsUpdate::Unchanged);
    }
    let mut text = serde_json::to_string_pretty(&document)?;
    text.push('\n');
    Ok(ImportsUpdate::Write(text))
}

/// Adds the imports to the package.json in `root`, if there is one. Problems
/// are printed as warnings: they never fail the build.
pub fn update(root: &Utf8Path) {
    let path = root.join("package.json");
    let existing = crate::fs::read(&path).ok();
    match add_gild_imports(existing.as_deref()) {
        Ok(ImportsUpdate::Unchanged) => (),
        Ok(ImportsUpdate::Write(text)) => {
            if let Err(error) = crate::fs::write(&path, &text) {
                warn(format!("Gild could not update package.json: {error:?}"));
            }
        }
        Ok(ImportsUpdate::Conflict { key, existing }) => warn(format!(
            "package.json gives `{key}` the value {existing}, so Gild left it as it is. \
Editors may not resolve `#gild/...` imports in FFI files until it is removed."
        )),
        Err(error) => warn(format!(
            "package.json isn't valid JSON, so Gild didn't add the `#gild/...` \
imports to it: {error}"
        )),
    }
}

fn warn(text: String) {
    let buffer_writer = crate::cli::stderr_buffer_writer();
    let mut buffer = buffer_writer.buffer();
    Diagnostic {
        title: "package.json not updated".into(),
        text,
        level: Level::Warning,
        location: None,
        hint: None,
    }
    .write(&mut buffer);
    buffer_writer
        .print(&buffer)
        .expect("Writing warning to stderr");
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRIES: &str = r##"  "imports": {
    "#gild/prelude": "./_gild/dev/javascript/prelude.mjs",
    "#gild/option": "./_gild/dev/javascript/gleam_stdlib/gleam/option.mjs"
  }"##;

    fn written(update: ImportsUpdate) -> String {
        match update {
            ImportsUpdate::Write(text) => text,
            ImportsUpdate::Unchanged | ImportsUpdate::Conflict { .. } => {
                panic!("expected Write")
            }
        }
    }

    #[test]
    fn no_package_json_is_unchanged() {
        assert!(matches!(
            add_gild_imports(None).unwrap(),
            ImportsUpdate::Unchanged
        ));
    }

    #[test]
    fn adds_imports_and_keeps_key_order() {
        let text = written(
            add_gild_imports(Some(r#"{"name":"x","type":"module","dependencies":{}}"#)).unwrap(),
        );
        assert_eq!(
            text,
            format!(
                "{{\n  \"name\": \"x\",\n  \"type\": \"module\",\n  \"dependencies\": {{}},\n{ENTRIES}\n}}\n"
            )
        );
    }

    #[test]
    fn keeps_other_imports() {
        let text =
            written(add_gild_imports(Some(r##"{"imports": {"#app/*": "./src/*.js"}}"##)).unwrap());
        assert!(text.contains(r##""#app/*": "./src/*.js""##));
        assert!(text.contains(r##""#gild/prelude": "./_gild/dev/javascript/prelude.mjs""##));
        assert!(text.contains(
            r##""#gild/option": "./_gild/dev/javascript/gleam_stdlib/gleam/option.mjs""##
        ));
    }

    #[test]
    fn already_present_is_unchanged() {
        let first = written(add_gild_imports(Some(r#"{"name": "x"}"#)).unwrap());
        assert!(matches!(
            add_gild_imports(Some(&first)).unwrap(),
            ImportsUpdate::Unchanged
        ));
    }

    #[test]
    fn already_present_in_other_formatting_is_unchanged() {
        let compact = r##"{"imports":{"#gild/prelude":"./_gild/dev/javascript/prelude.mjs","#gild/option":"./_gild/dev/javascript/gleam_stdlib/gleam/option.mjs"}}"##;
        assert!(matches!(
            add_gild_imports(Some(compact)).unwrap(),
            ImportsUpdate::Unchanged
        ));
    }

    #[test]
    fn different_value_is_a_conflict() {
        let update = add_gild_imports(Some(
            r##"{"imports": {"#gild/prelude": "./elsewhere.mjs"}}"##,
        ))
        .unwrap();
        match update {
            ImportsUpdate::Conflict { key, existing } => {
                assert_eq!(key, "#gild/prelude");
                assert_eq!(existing, "\"./elsewhere.mjs\"");
            }
            ImportsUpdate::Unchanged | ImportsUpdate::Write(_) => panic!("expected Conflict"),
        }
    }

    #[test]
    fn imports_that_is_not_an_object_is_a_conflict() {
        assert!(matches!(
            add_gild_imports(Some(r#"{"imports": 1}"#)).unwrap(),
            ImportsUpdate::Conflict { key: "imports", .. }
        ));
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(add_gild_imports(Some("{")).is_err());
    }
}
