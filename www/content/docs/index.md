---
title: What is tidy?
summary: tidy is a code formatter written in Rust. One binary prints what Prettier prints, for every language it supports.
group: About
order: 1
---

tidy is a code formatter. You give it a file and it prints that file formatted. It is a single native binary: it parses, formats and prints in Rust, with no Node process in the loop.

Its output is Prettier's, byte for byte, checked against Prettier on a 12,000-file corpus. Where tidy prints something else, it's listed in [Deviations](/docs/deviations/), with the reason.

```sh
$ curl -fsSL https://tidy.lukeed.com | sh
$ tidy up
```

Three commands: `tidy` prints a formatted file, `tidy up` rewrites files in place, and `tidy check` names the ones that need it. `up` and `check` take this folder when you name no paths. Both of the last two take `--staged` or `--changed`, so a hook or a CI job can format only what a commit or a branch touched.

## Why it exists

Prettier settled the argument about code style, and the cost of that is a Node process that reads, parses and prints every file. On a large repository that is tens of seconds in CI and a visible pause on save.

Several formatters are faster. Most ask you to accept a different style, which means a one-time diff across the whole repository and a new argument about the parts that changed. tidy takes the other path: keep the style, replace the engine. A formatter that prints _almost_ Prettier's output can't be adopted without a migration, however fast it is.

## What you get

- **The same output.** 100% of 3,906 JavaScript files and 3,308 of 3,309 TypeScript files in the bench corpus match Prettier byte for byte.
- **One binary.** No `node_modules`, no plugin registration. XML, TOML, Dockerfiles and INI are built in, which in Prettier are four separate plugins.
- **Every language in one pass.** Styles and scripts inside HTML and Vue, code blocks and front matter inside Markdown, and CSS, GraphQL and HTML inside JavaScript template literals.
- **Stable output.** Where Prettier's output would change on a second run, tidy prints where it settles, so `tidy check` stays green. See [Stability](/docs/technical-details/#stability).
- **Prettier's options.** `tidy.json` takes the options you already know, in the same shapes. [`.editorconfig`](/docs/editorconfig/) is read too.

## How fast

Checking every file of a 12,071-file corpus of every language except XML, using all cores on an M1 Max:

| Tool     |      Time |
| -------- | --------: |
| tidy     |    280 ms |
| bun fmt  |    569 ms |
| oxfmt    |  1,232 ms |
| dprint   |  3,474 ms |
| Prettier | 18,548 ms |

[Benchmarks](/docs/benchmarks/) has every corpus, the method, and the numbers with embedded code formatted too.

## What it does not do

tidy doesn't lint. It has no rules, no autofixes, and no opinions about your code beyond its layout. Keep a linter beside it: see [Linters](/docs/linters/).

It also has no plugin system. The languages it formats are the ones in the binary, and a language it doesn't know needs another formatter.

## Where to go next

- [Install](/docs/install/): the install script, a prebuilt binary, cargo or mise.
- [CLI](/docs/cli/): every flag, with examples.
- [Options](/docs/options/): every option, and the Prettier option it matches.
- [Comparison](/docs/comparison/): tidy next to Prettier, Biome, oxfmt, dprint and `bun fmt`.
