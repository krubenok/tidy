# Tidy with the CSharpier CLI

Use this optional .NET tool to keep an existing CSharpier 1.4.2 workflow. It provides the `csharpier` command, including `format`, `check`, `pipe-files` and `server`. The normal `tidy` executable has no dependency on this project.

The build combines the [MIT-licensed CLI](https://github.com/belav/csharpier/tree/611c9381ccefc41df48949f128cbdc3a541384f6) with Tidy's Rust C# formatter, Roslyn for diagnostics and a System.Xml-based printer. Neither package references or ships CSharpier.Core. The separate benchmark and oracle projects still use it for comparison. The CLI still selects files and reads .csharpierrc, .csharpierignore and EditorConfig. This includes file-specific overrides, negated patterns, generated files and XML whitespace settings. Keep those files in place. No config migration or separate CSharpier installation is needed.

## Build

From `integrations/csharpier`, use Git, Python 3.10+, the repository's Rust toolchain and the .NET 10 SDK.

```sh
python3 build.py
python3 test.py
```

The build fetches the pinned sources and restores NuGet and Cargo dependencies. Pass `--source /path/to/csharpier` to use a checkout containing the pinned commit. The tests install both packages in a temporary directory and start an editor server on loopback. To compare with the official CLI, pass `--reference /path/to/csharpier` to `test.py`.

Each build includes a release worker for the build host. For a shared feed, build the worker on each additional host from the same revision and include all workers in one package. A Linux x64 packaging host can include macOS and Windows workers with the following command.

```sh
python3 build.py --worker osx-arm64=/path/to/mac/target/release/tidy-csharp-worker --worker win-x64=/path/to/windows/target/release/tidy-csharp-worker.exe
```

The host looks under `workers/<.NET runtime identifier>/` beside `CSharpier.dll`. C# requests fail explicitly on platforms without a bundled worker. Use a Unix packaging host to retain Unix executable permissions. Keep one immutable build per package version in your private feed.

## Install

Copy both packages from `target/` to a local NuGet source or your private feed. To try the tool alongside an existing installation, run these commands from this folder.

```sh
dotnet tool install Tidy.CSharpier --version 1.4.2.1 --source ./target --tool-path ./target/tools
./target/tools/csharpier check /path/to/solution
```

For a repository with a local tool manifest, replace the existing tool entry on a branch. Run from the consuming repository with the package source available to every developer and CI worker.

```sh
dotnet tool uninstall --local csharpier
dotnet tool install --local Tidy.CSharpier --version 1.4.2.1 --source /path/to/feed
dotnet csharpier check .
```

Commit the manifest change. Configure the feed for `dotnet tool restore`. Editors that locate the command directly can use the installed executable. Extensions that look for a package named `CSharpier` may need an explicit executable path.

For MSBuild, replace the `CSharpier.MsBuild` package reference with `Tidy.CSharpier.MsBuild` version `1.4.2.1` and keep `PrivateAssets="all"`. The targets keep the CSharpier properties, including `CSharpier_Check` and `CSharpier_Bypass`. Debug formats by default and Release checks. A nonzero formatter exit fails the build. To roll back, restore the original manifest and package reference and run the restores again.

## Execution and validation

- A bounded pool of Rust processes reuses parser and printer buffers. Workers receive length-prefixed UTF-8 in memory. Only the host writes files. Unchanged files return a status without a second copy of the source.
- Tidy verifies C# syntax across the preprocessor branches it formats. On changed C# the host also checks input and output for Roslyn syntax errors by default. The CLI's `--skip-validation` flag skips that extra check. Native parser failures, excessive recursion and directive complexity stop the write for that file.
- The script adapter protects `#r` and `#load` while the regular worker formats the body. It restores a missing final semicolon to preserve expression results and checks Roslyn script equivalence and directives. Scripts requiring script-only syntax or a reorder that changes the Roslyn tree can fail validation.
- XML layout preserves mixed text, entities and `xml:space="preserve"`. Documents with CSharpier ignore comments are left intact. DTDs and nesting beyond 512 elements are rejected. Whitespace and line wrapping can differ from CSharpier on complex XML and XAML.
- The tool isolates its cache by worker and host code, uses 128-bit hashes and tolerates a read-only cache directory. The CLI keeps `check` uncached unless given `--use-cache`.
- Test a clean checkout with both tools, compare the written files, then run the solution's builds and tests. The native parser can differ from Roslyn on unusual or invalid input. F# and Razor are outside this integration.
