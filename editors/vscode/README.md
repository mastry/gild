# Gild for VS Code

Syntax highlighting, snippets and language server support for Gild.

The language server is `gild lsp`, built into the compiler. It provides
diagnostics, hover, go-to-definition, references, rename, completion, code
actions and formatting.

## Setup

The extension runs `gild` from the PATH. If `gild` isn't on the PATH, set
`gild.path` to the executable, for example:

```json
{ "gild.path": "/path/to/gild/target/release/gild" }
```

Relative paths are resolved against the workspace folders, only in trusted
workspaces. In untrusted workspaces VS Code also ignores a `gild.path` set in
the workspace's settings. Without a setting, `gild` is looked up on the PATH
(absolute entries only, never the current directory), so a cloned repo can't
make the extension run its own executable.

### `.gleam` files

The compiler also reads `.gleam` files. By default the extension leaves them
alone, so they don't conflict with the Gleam extension. To have the Gild
extension handle them (Gild highlighting and the Gild language server), set:

```json
{ "gild.handleGleamFiles": true }
```

The setting can be per workspace, so you can turn it on only in Gild
projects. Turning it off hands open `.gleam` files back to the Gleam
extension, or to plain text if the Gleam extension isn't installed.

### Doc comments

`///` and `////` doc comments are shown in italics, and `` `code` `` inside them
is highlighted as inline code, so they stand apart from `//` comments. To style
them yourself, target the scopes `comment.line.documentation.gild` and
`comment.line.documentation.module.gild` in `editor.tokenColorCustomizations`.
If you set your own `textMateRules` there, they replace this default, so
include a rule for these scopes to keep the italics.

## Development

```sh
cd editors/vscode
npm ci
npm run build       # bundle to out/extension.js
npm run typecheck
npm test            # grammar snapshot tests (test/grammar/*.gild)
npm run package     # build gild-<version>.vsix
code --install-extension gild-*.vsix
```

To debug, open `editors/vscode` in VS Code and press F5.

After a grammar change, run `npm run test:update` and review the snapshot
diff.

## License

Apache-2.0. Derived from
[gleam-lang/vscode-gleam](https://github.com/gleam-lang/vscode-gleam)
(commit `b062e87`).
