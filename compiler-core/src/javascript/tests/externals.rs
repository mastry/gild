// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2021 The Gleam contributors

use crate::{assert_js, assert_module_error, assert_ts_def};

#[test]
fn type_() {
    assert_js!(r#"pub type Thing"#,);
}

#[test]
fn module_fn() {
    assert_js!(
        r#"
@external(javascript, "utils", "inspect")
fn show(x: anything) -> Nil"#,
    );
}

#[test]
fn at_namespace_module() {
    assert_js!(
        r#"
@external(javascript, "@namespace/package", "inspect")
fn show(x: anything) -> Nil"#,
    );
}

#[test]
fn pub_module_fn() {
    assert_js!(
        r#"
@external(javascript, "utils", "inspect")
pub fn show(x: anything) -> Nil"#,
    );
}

#[test]
fn pub_module_fn_typescript() {
    assert_ts_def!(
        r#"
@external(javascript, "utils", "inspect")
pub fn show(x: anything) -> Nil"#,
    );
}

#[test]
fn same_name_external() {
    assert_js!(
        r#"
@external(javascript, "thingy", "fetch")
pub fn fetch(request: Nil) -> Nil"#,
    );
}

#[test]
fn same_module_multiple_imports() {
    assert_js!(
        r#"
@external(javascript, "./the/module.mjs", "one")
pub fn one() -> Nil

@external(javascript, "./the/module.mjs", "two")
pub fn two() -> Nil
"#,
    );
}

#[test]
fn duplicate_import() {
    assert_js!(
        r#"
@external(javascript, "./the/module.mjs", "dup")
pub fn one() -> Nil

@external(javascript, "./the/module.mjs", "dup")
pub fn two() -> Nil
"#,
    );
}

#[test]
fn name_to_escape() {
    assert_js!(
        r#"
@external(javascript, "./the/module.mjs", "one")
pub fn class() -> Nil
"#,
    );
}

#[test]
fn external_type_typescript() {
    assert_ts_def!(
        r#"pub type Queue(a)

@external(javascript, "queue", "new")
pub fn new() -> Queue(a)
"#,
    );
}

// https://github.com/gleam-lang/gleam/issues/1636
#[test]
fn external_fn_escaping() {
    assert_js!(
        r#"
@external(javascript, "./ffi.js", "then")
pub fn then(a: a) -> b"#,
    );
}

// https://github.com/gleam-lang/gleam/issues/1954
#[test]
fn pipe_variable_shadow() {
    assert_js!(
        r#"
@external(javascript, "module", "string")
fn name() -> String

pub fn main() {
  let name = name()
  name
}
"#
    );
}

// https://github.com/gleam-lang/gleam/issues/2090
#[test]
fn tf_type_name_usage() {
    assert_ts_def!(
        r#"
pub type TESTitem

@external(javascript, "it", "one")
pub fn one(a: TESTitem) -> TESTitem
"#
    );
}

#[test]
fn attribute_erlang() {
    assert_js!(
        r#"
@external(erlang, "one", "one_erl")
pub fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn attribute_javascript() {
    assert_js!(
        r#"
@external(javascript, "./one.mjs", "oneJs")
pub fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn erlang_and_javascript() {
    assert_js!(
        r#"
@external(erlang, "one", "one")
@external(javascript, "./one.mjs", "oneJs")
pub fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn private_attribute_erlang() {
    assert_js!(
        r#"
@external(erlang, "one", "one_erl")
fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn private_attribute_javascript() {
    assert_js!(
        r#"
@external(javascript, "./one.mjs", "oneJs")
fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn private_erlang_and_javascript() {
    assert_js!(
        r#"
@external(erlang, "one", "one")
@external(javascript, "./one.mjs", "oneJs")
fn one(x: Int) -> Int {
  todo
}

pub fn main() {
  one(1)
}
"#
    );
}

#[test]
fn no_body() {
    assert_js!(
        r#"
@external(javascript, "one", "one")
pub fn one(x: Int) -> Int
"#
    );
}

#[test]
fn no_module() {
    assert_module_error!(
        r#"
@external(javascript, "", "one")
pub fn one(x: Int) -> Int {
  1
}
"#
    );
}

#[test]
fn inline_function() {
    assert_module_error!(
        r#"
@external(javascript, "blah", "(x => x)")
pub fn one(x: Int) -> Int {
  1
}
"#
    );
}

#[test]
fn erlang_only() {
    assert_js!(
        r#"
pub fn should_be_generated(x: Int) -> Int {
  x
}

@external(erlang, "one", "one")
pub fn should_not_be_generated(x: Int) -> Int
"#
    );
}

#[test]
fn both_externals_no_valid_impl() {
    assert_js!(
        r#"
@external(javascript, "one", "one")
pub fn js() -> Nil

@external(erlang, "one", "one")
pub fn erl() -> Nil

pub fn should_not_be_generated() {
  js()
  erl()
}
"#
    );
}

#[test]
fn discarded_names_in_external_are_passed_correctly() {
    assert_js!(
        r#"
@external(javascript, "wibble", "wobble")
pub fn woo(_ignored: a) -> Nil
"#
    );
}

// `@external(javascript, method: "name")` and the other binding forms
// compile to a small wrapper function in the module.

#[test]
fn binding_method() {
    assert_js!(
        r#"
@external(javascript, method: "prepare")
pub fn prepare(db: Int, sql: String) -> Int
"#
    );
}

#[test]
fn binding_method_variadic() {
    assert_js!(
        (
            "gleam_javascript",
            "gleam/javascript/array",
            "pub type Array(a)"
        ),
        r#"
import gleam/javascript/array.{type Array}

@external(javascript, method: "bind", variadic: True)
pub fn bind(statement: Int, first: Int, values: Array(Int)) -> Int
"#
    );
}

#[test]
fn binding_get() {
    assert_js!(
        r#"
@external(javascript, get: "length")
pub fn length(text: String) -> Int
"#
    );
}

#[test]
fn binding_set() {
    assert_js!(
        r#"
@external(javascript, set: "href")
pub fn set_href(anchor: Int, href: String) -> Nil
"#
    );
}

#[test]
fn binding_new_dotted() {
    assert_js!(
        r#"
@external(javascript, new: "Intl.NumberFormat")
pub fn number_format(locale: String) -> Int
"#
    );
}

#[test]
fn binding_global() {
    assert_js!(
        r#"
@external(javascript, global: "URL.createObjectURL")
pub fn create_object_url(blob: Int) -> String
"#
    );
}

#[test]
fn binding_global_no_arguments() {
    assert_js!(
        r#"
@external(javascript, global: "Date.now")
pub fn now() -> Int
"#
    );
}

#[test]
fn binding_private_is_not_exported() {
    assert_js!(
        r#"
@external(javascript, get: "length")
fn length(text: String) -> Int

pub fn main() {
  length("abc")
}
"#
    );
}

#[test]
fn binding_unused_is_not_generated() {
    assert_js!(
        r#"
@external(javascript, get: "length")
fn length(text: String) -> Int

pub fn main() {
  1
}
"#
    );
}

#[test]
fn binding_parameter_named_like_a_global() {
    assert_js!(
        r#"
@external(javascript, global: "document.createElement")
pub fn create(document: String) -> Int
"#
    );
}

#[test]
fn binding_name_needing_escape() {
    assert_js!(
        r#"
@external(javascript, get: "class")
pub fn class(element: Int) -> String
"#
    );
}

#[test]
fn binding_with_body_uses_binding() {
    assert_js!(
        r#"
@external(javascript, get: "length")
pub fn length(text: String) -> Int {
  0
}
"#
    );
}

#[test]
fn binding_typescript() {
    assert_ts_def!(
        r#"
@external(javascript, method: "prepare")
pub fn prepare(db: Int, sql: String) -> Int
"#
    );
}

#[test]
fn binding_global_named_like_the_function() {
    assert_js!(
        r#"
@external(javascript, global: "fetch")
pub fn fetch(url: String) -> Int
"#
    );
}

#[test]
fn binding_new_named_like_an_imported_constructor() {
    assert_js!(
        ("thepackage", "other", "pub type Response { Response(Int) }"),
        r#"
import other.{Response}

@external(javascript, new: "Response")
pub fn new_response(body: String) -> Int

pub fn main() {
  Response(1)
}
"#
    );
}
