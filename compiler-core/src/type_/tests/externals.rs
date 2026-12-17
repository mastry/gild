// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

use crate::{
    assert_js_module_error, assert_js_module_infer, assert_module_error, assert_module_infer,
};

// https://github.com/gleam-lang/gleam/issues/2324
#[test]
fn javascript_only_function_used() {
    let module = r#"@external(javascript, "one", "two")
fn js_only() -> Int

pub fn main() {
  js_only()
}
"#;
    assert_js_module_infer!(module, vec![("main", "fn() -> Int")]);
}

#[test]
fn erlang_only_function_used_by_javascript_module() {
    let module = r#"@external(erlang, "one", "two")
fn erlang_only() -> Int

pub fn main() {
  erlang_only()
}
"#;
    assert_js_module_error!(module);
}

#[test]
fn unused_erlang_only_function_is_not_rejected_on_javascript_target() {
    assert_js_module_infer!(
        r#"@external(erlang, "one", "two")
fn erlang_only() -> Int

pub fn main() {
  10
}
"#,
        vec![("main", "fn() -> Int")]
    );
}

#[test]
fn erlang_only_function_with_javascript_external() {
    let module = r#"
@external(erlang, "one", "two")
fn erlang_only() -> Int

@external(javascript, "one", "two")
fn all_targets() -> Int {
  erlang_only()
}

pub fn main() {
  all_targets()
}
    "#;

    assert_js_module_infer!(module, vec![("main", "fn() -> Int")]);
}

#[test]
fn javascript_only_function_with_erlang_external() {
    let module = r#"
@external(javascript, "one", "two")
fn javascript_only() -> Int

@external(erlang, "one", "two")
fn all_targets() -> Int {
  javascript_only()
}

pub fn main() {
  all_targets()
}
    "#;

    assert_js_module_infer!(module, vec![("main", "fn() -> Int")]);
}

#[test]
fn javascript_only_function_with_javascript_external() {
    let module = r#"@external(javascript, "one", "two")
fn javascript_only() -> Int

@external(javascript, "one", "two")
pub fn uh_oh() -> Int {
  javascript_only()
}
"#;
    assert_js_module_infer!(module, vec![("uh_oh", "fn() -> Int")]);
}

#[test]
fn erlang_only_function_with_erlang_external() {
    let module = r#"@external(erlang, "one", "two")
fn erlang_only() -> Int

@external(erlang, "one", "two")
pub fn uh_oh() -> Int {
  erlang_only()
}
"#;
    assert_js_module_error!(module);
}

#[test]
fn erlang_targeted_function_is_not_compiled() {
    let module = r#"@target(erlang)
pub fn erlang_only() -> Int {
  javascript_only()
}

@external(javascript, "one", "two")
fn javascript_only() -> Int
    "#;
    assert_js_module_infer!(module, vec![]);
}

#[test]
fn javascript_targeted_function_cant_contain_erlang_only_function() {
    let module = r#"@target(javascript)
pub fn javascript_only() -> Int {
  erlang_only()
}

@external(erlang, "one", "two")
fn erlang_only() -> Int
    "#;
    assert_js_module_error!(module);
}

#[test]
fn imported_erlang_only_function() {
    assert_module_error!(
        (
            "module",
            r#"@external(erlang, "one", "two")
pub fn erlang_only() -> Int"#
        ),
        "import module
pub fn main() {
  module.erlang_only()
}",
    );
}

#[test]
fn erlang_only_constant() {
    assert_module_error!(
        (
            "module",
            r#"@external(erlang, "one", "two")
fn erlang_only() -> Int
const constant = erlang_only
pub const erlang_only_constant = constant
"#
        ),
        "import module
pub fn main() {
  module.erlang_only_constant()
}",
    );
}

#[test]
fn public_javascript_external() {
    let module = r#"@external(javascript, "one", "two")
pub fn main() -> Int
"#;
    assert_js_module_infer!(module, vec![("main", "fn() -> Int")]);
}

#[test]
fn public_erlang_external() {
    let module = r#"@external(erlang, "one", "two")
pub fn main() -> Int
"#;
    assert_js_module_error!(module);
}

#[test]
fn unsupported_target_for_unused_import() {
    // If we import a function which doesn't support JavaScript, even if we
    // don't use it, the compiler should error
    assert_module_error!(
        (
            "mod",
            r#"@external(erlang, "wibble", "wobble") pub fn wobble()"#
        ),
        "import mod.{wobble}"
    );
}

#[test]
fn supported_target_for_imported_value() {
    assert_module_infer!(
        (
            "mod",
            r#"@external(javascript, "wibble", "wobble") pub fn wobble() -> Int"#
        ),
        "import mod.{wobble}
pub const wobble = wobble",
        vec![("wobble", "fn() -> Int")],
    );
}

#[test]
fn javascript_mjs() {
    assert_js_module_infer!(
        r#"@external(javascript, "one.mjs", "two")
pub fn main() -> Int
"#,
        vec![("main", "fn() -> Int")]
    );
}

#[test]
fn javascript_cjs() {
    assert_js_module_infer!(
        r#"@external(javascript, "one.cjs", "two")
pub fn main() -> Int
"#,
        vec![("main", "fn() -> Int")]
    );
}

// `@external(javascript, method: "name")` and the other binding forms.

#[test]
fn binding_requires_annotations() {
    assert_module_error!(
        r#"@external(javascript, method: "prepare")
pub fn prepare(db, sql: String) -> Int
"#
    );
}

#[test]
fn binding_async() {
    assert_module_error!(
        r#"@external(javascript, method: "prepare")
pub async fn prepare(db: Int, sql: String) -> Int
"#
    );
}

#[test]
fn binding_invalid_method_name() {
    assert_module_error!(
        r#"@external(javascript, method: "has-dash")
pub fn f(x: Int) -> Int
"#
    );
}

#[test]
fn binding_invalid_global_path() {
    assert_module_error!(
        r#"@external(javascript, global: "URL..x")
pub fn f(x: Int) -> Int
"#
    );
}

#[test]
fn binding_dotted_global_path_is_valid() {
    assert_module_infer!(
        r#"@external(javascript, global: "URL.createObjectURL")
pub fn f(x: Int) -> String
"#,
        vec![("f", "fn(Int) -> String")]
    );
}

#[test]
fn binding_dotted_method_name_is_invalid() {
    assert_module_error!(
        r#"@external(javascript, method: "a.b")
pub fn f(x: Int) -> Int
"#
    );
}

#[test]
fn binding_method_needs_a_receiver() {
    assert_module_error!(
        r#"@external(javascript, method: "now")
pub fn now() -> Int
"#
    );
}

#[test]
fn binding_get_takes_one_argument() {
    assert_module_error!(
        r#"@external(javascript, get: "length")
pub fn length(a: String, b: Int) -> Int
"#
    );
}

#[test]
fn binding_set_takes_two_arguments() {
    assert_module_error!(
        r#"@external(javascript, set: "href")
pub fn set_href(a: String) -> Nil
"#
    );
}

#[test]
fn binding_set_returns_nil() {
    assert_module_error!(
        r#"@external(javascript, set: "href")
pub fn set_href(a: String, b: String) -> Int
"#
    );
}

#[test]
fn binding_new_and_global_take_any_number() {
    assert_module_infer!(
        r#"@external(javascript, new: "Date")
pub fn now() -> Int

@external(javascript, global: "f")
pub fn f(a: Int, b: Int, c: Int) -> Int
"#,
        vec![("f", "fn(Int, Int, Int) -> Int"), ("now", "fn() -> Int")]
    );
}

#[test]
fn binding_variadic_needs_array() {
    assert_module_error!(
        r#"@external(javascript, global: "Math.max", variadic: True)
pub fn max(values: List(Int)) -> Int
"#
    );
}

#[test]
fn binding_variadic_needs_a_parameter() {
    assert_module_error!(
        r#"@external(javascript, global: "Math.random", variadic: True)
pub fn random() -> Float
"#
    );
}

#[test]
fn binding_variadic_accepts_array() {
    assert_module_infer!(
        ("gleam/javascript/array", "pub type Array(a)"),
        r#"import gleam/javascript/array.{type Array}

@external(javascript, global: "Math.max", variadic: True)
pub fn max(values: Array(Int)) -> Int
"#,
        vec![("max", "fn(Array(Int)) -> Int")]
    );
}

#[test]
fn binding_variadic_rejects_another_array_type() {
    assert_module_error!(
        ("other/array", "pub type Array(a)"),
        r#"import other/array.{type Array}

@external(javascript, global: "Math.max", variadic: True)
pub fn max(values: Array(Int)) -> Int
"#
    );
}

#[test]
fn binding_with_body_allowed() {
    assert_module_infer!(
        r#"@external(javascript, get: "length")
pub fn length(a: String) -> Int {
  0
}
"#,
        vec![("length", "fn(String) -> Int")]
    );
}

#[test]
fn binding_used_by_javascript_module() {
    assert_js_module_infer!(
        r#"@external(javascript, get: "length")
fn length(a: String) -> Int

pub fn main() {
  length("abc")
}
"#,
        vec![("main", "fn() -> Int")]
    );
}
