---
title: Configuration file
summary: Where tidy looks for tidy.json, how the nearest one wins, and how it stacks with .editorconfig and the command line.
group: Configuration
order: 1
---

tidy reads one config file per file it formats: the nearest one above it. There is no `extends`, no cascade of several configs, and no plugin resolution.

`tidy init` writes one in the current folder. If a Prettier or oxfmt config is there, it migrates that config. See [init](/docs/cli/#init).

## File names

In each folder, tidy looks for these, in this order, and uses the first it finds:

1. `tidy.json`
2. `tidy.jsonc`
3. `tidy.toml`

`tidy.json` is parsed as JSONC, so comments and trailing commas are fine in it too. The `.jsonc` name exists only to say so.

```json [tidy.json]
{
  "width": 100,
  "js": { "semi": false, "quote": "single" },
  "markdown": { "wrap": "always" }
}
```

```toml [tidy.toml]
width = 100

[js]
semi = false
quote = "single"

[markdown]
wrap = "always"
```

The two are the same config. Keys are identical; TOML tables are the language sections.

## Which config a file gets

For each file, tidy walks up from the file's own folder and uses the first config it finds. It stops at the root of the filesystem.

```
repo/
  tidy.json            ← used by everything below, except
  src/
    app.ts
  vendor/
    tidy.json          ← used by everything in vendor/
    legacy.js
```

Configs do not merge. `vendor/legacy.js` takes `vendor/tidy.json` and nothing from `repo/tidy.json`. If you want shared values, repeat them.

## Shared keys and language sections

A key at the top level applies to every language that has it. A key inside a language section applies to that language only, and wins:

```json [tidy.json]
{
  "width": 100,
  "quote": "single",
  "markdown": { "width": 80, "wrap": "always" }
}
```

Everything is formatted at 100 columns with single quotes; Markdown prose wraps at 80. Without `"wrap": "always"`, Markdown keeps its prose lines as written, as Prettier's `proseWrap` does by default.

The sections are `html`, `vue`, `astro`, `svelte`, `handlebars`, `css`, `sass`, `json`, `yaml`, `toml`, `xml`, `markdown`, `dockerfile`, `ini`, `graphql`, `csharp` and `js`. `css` covers SCSS, Less and Sass, and `sass` overrides it for Sass; `json` covers JSONC and JSON5; `js` covers TypeScript and JSX. See [Options](/docs/options/) for what each accepts.

## What wins

From weakest to strongest:

1. tidy's defaults, which are Prettier's, or CSharpier's for C#.
2. `.editorconfig`, or `.csharpierrc*` for C# when present. See [CSharpier projects](#csharpier-projects) and [EditorConfig](/docs/editorconfig/).
3. The nearest `tidy.json`, `tidy.jsonc` or `tidy.toml`: first its shared keys, then its language section.
4. Options given on the command line.

```sh
# the config says 100; this run uses 120
$ tidy up . --width 120
```

## CSharpier projects

For C# files, tidy reads the nearest `.csharpierrc`, `.csharpierrc.json`, `.csharpierrc.yaml` or `.csharpierrc.yml`, walking to the filesystem root. When several names exist in one folder, that order decides. A nearer config replaces the parent config, without merging. JSON or YAML is detected from the contents, as in CSharpier 1.4.2.

```yaml [.csharpierrc]
printWidth: 100
indentSize: 4
useTabs: false
endOfLine: auto
overrides:
  - files: "tests/**/*.{cs,csx}"
    formatter: csharp
    indentSize: 2
```

`printWidth`, `indentSize`, `useTabs` and `endOfLine` map to tidy's `width`, `indent`, `tabs` and `eol`. CSharpier's `auto` keeps the file's first line ending. Defaults are 100 columns, four spaces, and automatic line endings. Unknown CSharpier keys are ignored, as upstream does. YAML aliases are not supported by tidy's config reader.

The last matching override wins. It replaces the top-level options, so omitted properties take CSharpier's defaults, not the top-level values. Set `formatter: csharp` in each override that should format C#. An override without a recognized formatter disables C# formatting for its matches. Globs with slashes are relative to the config folder; globs without slashes match filenames anywhere below it. A leading slash anchors at the config folder. Brace sets and `**` are supported.

`.cs` files use C# by default. Overrides can select C# for otherwise unknown extensions, such as `.cst` or `.csx`. Recognized non-C# languages keep tidy's normal formatter. EditorConfig can select an unknown extension with `csharpier_formatter = csharp`.

Any ancestor `.csharpierrc*` suppresses EditorConfig for C#, even if the EditorConfig is nearer. With no CSharpier config, EditorConfig sections inherit up to `root = true`. C# follows CSharpier's rules:

- Only `indent_style = tab` enables tabs. `indent_size = tab` uses `tab_width` but does not enable tabs.
- With tabs, `tab_width` wins over numeric `indent_size`. With spaces, only `indent_size` sets the indent.
- `max_line_length` must be a positive number. `off`, `unset` and invalid values use the default of 100.
- `end_of_line` accepts `lf` and `crlf`. Other values use automatic endings.

The nearest tidy config still overrides this layer, first its shared keys and then its `csharp` section. CLI flags win last. For example, `"csharp": { "indent": 2 }` changes the indent but keeps CSharpier's width and line endings. `--config` selects a tidy config, not a CSharpier config. `--no-config` disables project config discovery, including CSharpier files.

File lookup belongs to the CLI and Rust's `config::Resolver`. The string-formatting APIs in Rust, Node and WASM do not read project files.

### CSharpier ignores

For C# only, tidy uses the nearest `.csharpierignore` with gitignore syntax. Its first matching result takes priority over all `.gitignore` files. If it has no matching rule, tidy checks `.gitignore` files nearest first, stopping at a `.git` directory or worktree file. Parent `.csharpierignore` files do not merge with nearer ones.

```gitignore [.csharpierignore]
Legacy/
**/App_Data/*.cs
!generated/
```

Within each ignore file, the last matching rule wins. A negation can re-include a gitignored directory, but ignoring a parent directory also ignores its children unless the parent is re-included. These rules apply to explicit paths and `--stdin=<path>` too. `--no-gitignore` disables `.gitignore` rules, not `.csharpierignore`.

CSharpier's default ignored directories are `bin`, `obj`, `node_modules` and `.git`. Ignore-file negations can re-include them. Generated files are skipped by name, including `TemporaryGeneratedFile_*`, `.designer.cs`, `.generated.cs`, `.g.cs` and `.g.i.cs`, and by leading comments containing `<autogenerated` or `<auto-generated`. Other languages keep tidy's existing ignore behavior, and directory walks still skip hidden folders and `node_modules`.

CSharpier-compatible XML formatting for `.csproj`, `.props`, `.targets` and `.slnx` is not implemented. tidy's existing XML formatter retains its Prettier-compatible behavior; CSharpier project options and ignores do not change it.

## Overriding the search

| Flag              | What it does                                                                        |
| ----------------- | ----------------------------------------------------------------------------------- |
| `--config <path>` | Use this file for every file, wherever they are. `.editorconfig` still applies.     |
| `--no-config`     | Read no config files, and no `.editorconfig`. Defaults and command-line flags only. |

`--no-config` is the way to see what tidy does with nothing set, which is what the comparisons on this site use.

## Errors

A config that does not parse, or that sets a key tidy does not know, stops the run with exit code `2` and a message that names the key:

```
tidy: tidy.json: unknown option `js.printWidth`
```

That's on purpose, since otherwise a typo in a config would quietly change the output. The option you want there is `width`, under `js` or at the top level. See [Options](/docs/options/) for the mapping from Prettier's names.
