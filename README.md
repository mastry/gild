<!--
  SPDX-License-Identifier: Apache-2.0
  SPDX-FileCopyrightText: 2020 The Gleam contributors
-->

# Gild

A statically typed functional language that compiles to JavaScript.

Gild is a JavaScript-only fork of [Gleam](https://github.com/gleam-lang/gleam)
with `async`/`await` and the `?` operator. It reads Gleam packages from Hex, so
existing Gleam libraries work as dependencies.

**Status:** early development. Not ready for use.

- The binary is `gild`. Source files are `.gild` and the project file is
  `gild.toml`.
- `.gleam` files and `gleam.toml` are still read, in the root package and in
  dependencies. A directory with both `gild.toml` and `gleam.toml` is an error,
  and so is a module defined by both `x.gild` and `x.gleam`.
- Gild has its own version. A package's `gleam = "..."` requirement is checked
  against the Gleam release Gild matches, 1.19.2.
- Publishing to Hex is disabled. Packages that use `async`, `await`, `?` or
  `.gild` files would break for Gleam users.
- Tests run with the bundled gleeunit, which finds `.gild` and `.gleam` test
  files.
- Deno projects with a `gild.toml` that restrict reads must include `gild.toml`
  in `javascript.deno.allow_read`, because gleeunit reads it. Projects with a
  `gleam.toml` keep `gleam.toml` there.

```sh
gild new my_project
cd my_project
gild run
gild test
```

## Packages

Gleam packages from Hex that support JavaScript work with Gild. Add them with
`gild add`, as in Gleam. For example, `gleam_time` gives a clock, calendar dates
and RFC 3339 timestamps, and `gleam_regexp` gives regular expressions.

Only `gleam_javascript`, `gild_stdlib` and `gleeunit` are bundled with the
compiler (see [stdlib/README.md](stdlib/README.md)). Everything else, including
`gleam_stdlib`, comes from Hex.

Packages that don't work:

- Erlang and Elixir packages. Gild builds only Gleam code.
- Functions with only an Erlang implementation, as in Gleam on JavaScript. A
  package such as `gleam_otp` compiles, but calling one of these functions is an
  "Unsupported target" error.
- Packages that need a version of `gleam_javascript` other than the bundled
  one. Dependency resolution fails with a hint that the package is bundled.
- Packages that need a newer Gleam than 1.19.2, or use syntax added to Gleam
  after it.

A package can also depend on a JavaScript runtime. For example, one that uses
Node's `fs` doesn't run in a browser or a Cloudflare Worker.

## Errors

`value?` takes the value out of an `Ok`. On an `Error` the enclosing function
returns that `Error`, so the function must return a `Result`.

```gleam
pub fn add(a: String, b: String) -> Result(Int, Nil) {
  Ok(int.parse(a)? + int.parse(b)?)
}
```

The error types have to match. To let `?` convert an error to the function's
error type, mark the variant that wraps it with `@from`:

```gleam
pub type AppError {
  @from
  Parse(ParseError)
  @from
  Network(reason: JsError)
  NotFound
}

pub async fn load(url: String) -> Result(Int, AppError) {
  let text = get(url).await?   // Error(e) returns Error(Network(e))
  Ok(parse(text)?)             // Error(e) returns Error(Parse(e))
}
```

- A `@from` variant has exactly one field. The field's type is a custom type
  or a built in type such as `String`, not a type variable, tuple or function.
- A type can't have two `@from` variants for the same field type. When two
  variants wrap the same type, pick one, or leave both unmarked and convert
  with `result.map_error`.
- `?` converts in one step: it doesn't go through a second `@from` variant.
- Both error types must be known where the `?` is, so give the function a
  return annotation. Without one, the first `?` in the function sets its error
  type.
- Only `?` converts. A `Result` returned as it is must already have the
  function's error type.
- An opaque type's `@from` variants only apply in the module that defines it.

In an editor, hovering the `?` shows the variant it wraps the error in, and go
to definition on the `?` goes to that variant. When the error types don't
match, a quick fix on the `?` adds `@from` to a variant in the same module that
wraps the error.

## JavaScript interop

A function that only calls JavaScript can say which call to make, with no
JavaScript file:

```gleam
@external(javascript, method: "prepare")   // db.prepare(sql)
pub fn prepare(db: Database, sql: String) -> Statement

@external(javascript, get: "length")       // text.length
pub fn length(text: String) -> Int

@external(javascript, set: "href")         // anchor.href = url
pub fn set_href(anchor: Element, url: String) -> Nil

@external(javascript, new: "Date")         // new Date(milliseconds)
pub fn new_date(milliseconds: Int) -> Date

@external(javascript, global: "URL.createObjectURL")
pub fn create_object_url(blob: Blob) -> String
```

- `method`, `get` and `set` take the receiver as the first parameter. `new` and
  `global` take a name or a dotted path, such as `Intl.NumberFormat`.
- `variadic: True`, after `method`, `new` or `global`, spreads the last
  argument into the call. That parameter must be an `Array` from
  `gleam/javascript/array`; convert a list with `array.from_list`.
- The types are checked only as far as Gleam can see them. The signature is
  your promise about what the JavaScript returns, as with any external.

A binding can return a promise. Call it inside `promise.try_js` from
`gild/promise`, which turns a rejection or a synchronous throw into an `Error`:

```gleam
@external(javascript, method: "first")
fn first_raw(statement: Statement) -> JsPromise(Dynamic)

pub fn first(statement: Statement) -> Promise(Result(Dynamic, JsError)) {
  promise.try_js(fn() { first_raw(statement) })
}
```

Write a JavaScript file and use `@external(javascript, "./file.mjs", "name")`
when the code is more than one call, such as callbacks turned into a promise,
or when it builds Gleam values.

A JavaScript file that builds Gleam values imports them by a fixed name, which
works at any directory depth:

```js
import { Result$Ok, Result$Error, toList, BitArray } from "#gild/prelude";
import { Option$Some, Option$None } from "#gild/option";
```

When the build copies a JavaScript file into its output directory, it replaces
these names with paths relative to the copy. `gild build` also adds them to the
project's own package.json, if it has one, so editors resolve them. Importing
`../gleam.mjs` still works, but the number of `../` depends on where the file
is.

## Bundling for the browser or a Worker

`gild build` writes `_gild/bin/<package>.mjs`, a launcher that calls the `main`
function in the module named after the package. Run it with a JavaScript
runtime, or give it to a bundler such as [esbuild](https://esbuild.github.io) to
get a single file:

```sh
gild build
npx esbuild _gild/bin/my_project.mjs --bundle --minify --format=esm --outfile=dist/my_project.js
```

- The launcher imports other files in `_gild`, so bundle it before copying it
  anywhere else.
- `main` must be public, have no parameters and be in `src`. A package without
  such a `main` is a library, and has no launcher.
- The build manages `_gild/bin` and deletes other files in it.

A Cloudflare Worker exports its handlers instead of calling `main`, so it needs
its own JavaScript entry file. Import the functions you need from
`_gild/dev/javascript/<package>/<module>.mjs` and export them in the form the
Worker expects.

## Building

Requires a stable Rust toolchain and Node.js.

```sh
cargo build
cargo test --workspace
```

The compiler binary is at `target/debug/gild`.

## Credits

Gild started as a fork of the [Gleam](https://github.com/gleam-lang/gleam)
compiler, created by Louis Pilfold and the Gleam contributors, and is licensed
under the Apache License 2.0. See [LICENSE](LICENSE).
