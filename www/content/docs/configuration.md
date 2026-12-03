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

1. tidy's defaults: Prettier's, or the language's upstream formatter where Prettier does not cover it.
2. `.editorconfig` and language-specific project configs. See [EditorConfig](/docs/editorconfig/) and [Project configs](#project-configs).
3. The nearest `tidy.json`, `tidy.jsonc` or `tidy.toml`: first its shared keys, then its language section.
4. Options given on the command line.

```sh
# the config says 100; this run uses 120
$ tidy up . --width 120
```

## Project configs

Where a language follows a standalone formatter rather than Prettier, tidy can read that tool's project files so existing repositories work without a `tidy.json`. A tidy config still overrides them, first its shared keys and then its language section, and `--no-config` disables all config discovery. File lookup belongs to the CLI and Rust's `config::Resolver`; string-formatting APIs use only the options passed.

- **C# (CSharpier):** reads the nearest `.csharpierrc`, `.csharpierrc.json`, `.csharpierrc.yaml` or `.csharpierrc.yml` (JSON or YAML, including glob `overrides` and `formatter: csharp`), matching CSharpier 1.4.2. Any ancestor `.csharpierrc*` takes precedence over `.editorconfig` for C#; without one, C# reads `.editorconfig` with CSharpier's rules (including `csharpier_formatter = csharp`). For ignores, tidy reads the nearest `.csharpierignore` ahead of `.gitignore`, plus CSharpier's default ignores (`bin`, `obj`, `node_modules`, `.git`, and generated files). `--no-gitignore` disables `.gitignore`, not `.csharpierignore`. XML project files (`.csproj`, `.props`, `.targets`, `.slnx`) still use tidy's XML formatter.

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
