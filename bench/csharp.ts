// Times tidy's C# formatter against CSharpier's with the files already in memory, so that neither pays for starting a
// process or reading and writing files: CSharpier's CLI starts .NET, which `tidy check` doesn't, and that is most of
// the gap in bench/results/format/csharp.md. bench/csharp is tidy's harness and bench/csharp/csharpier CSharpier's;
// each formats every file once to warm up, then a pass per run, on one thread and on all of them. The corpus is
// bench/run.ts's C# corpus, in the temporary folder, by default: run `mise run bench -- --only csharp` once to make
// it. CSharpier comes from NuGet, so the .NET 10 SDK has to be installed.
//
// The results go to bench/results/format/csharp-memory.md, which bench/run.ts leaves alone.
//
//   mise run bench:csharp -- [--runs <n>] [--threads <n,...>] [<corpus>]
import { $ } from "bun";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { record } from "./results";

let args = Bun.argv.slice(2);
let option = (name: string) => {
  let at = args.indexOf(name);
  return at < 0 ? undefined : args.splice(at, 2)[1];
};
let runs = option("--runs") ?? "5";
let threads = option("--threads");
let corpus = args[0] ?? join(tmpdir(), "tidy-bench", "csharp");
if (!existsSync(corpus))
  throw new Error(
    `${corpus} isn't a folder: run \`mise run bench -- --only csharp\` to make the corpus`,
  );

let root = fileURLToPath(new URL("..", import.meta.url));
let target = join(root, "target", "csharp-bench");
await $`cargo build --release`
  .cwd(join(root, "bench/csharp"))
  .env({ ...process.env, CARGO_TARGET_DIR: target })
  .quiet();
let csharpier = join(root, "bench/csharp/csharpier");
await $`dotnet build -c Release`.cwd(csharpier).quiet();

type Report = {
  csharpier?: string;
  runtime?: string;
  files: number;
  bytes: number;
  rejects: number;
  results: { threads: number; best: number; median: number }[];
};

let options = ["--runs", runs, ...(threads ? ["--threads", threads] : [])];
let run = async (command: string[]) =>
  JSON.parse(await $`${command} ${corpus} ${options}`.text()) as Report;
let tidy = await run([join(target, "release/csharp-bench")]);
let reference = await run([
  "dotnet",
  join(csharpier, "bin/Release/net10.0/csharpier-bench.dll"),
]);

if (tidy.files !== reference.files || tidy.rejects !== reference.rejects)
  console.warn(
    `tidy read ${tidy.files} files and rejected ${tidy.rejects}; CSharpier read ${reference.files} and rejected ${reference.rejects}`,
  );

let milliseconds = (ms: number) =>
  `${ms.toLocaleString("en-US", { maximumFractionDigits: 0 })} ms`;
let rate = (ms: number) =>
  `${(tidy.bytes / 1024 / 1024 / (ms / 1000)).toFixed(1)} MiB/s`;
let rows = tidy.results.map((mine) => {
  let theirs = reference.results.find((it) => it.threads === mine.threads)!;
  return [
    `${mine.threads}`,
    milliseconds(mine.best),
    rate(mine.best),
    milliseconds(theirs.best),
    rate(theirs.best),
    `${(theirs.best / mine.best).toFixed(2)}x`,
  ];
});
for (let row of rows) console.log(row.join("  "));

let megabytes = (tidy.bytes / 1024 / 1024).toFixed(1);
let summary = `${tidy.files} files, ${megabytes} MiB, already in memory. Each tool formats every file once to warm up, then once per run; a time is the best of ${runs} runs. Each tidy worker keeps one \`csharp::Formatter\`, as \`tidy check\` does, and CSharpier calls \`CSharpFormatter.Format\`, as its CLI does. Neither starts a process or reads or writes a file.`;
let head = [
  "Threads",
  "tidy",
  "tidy speed",
  "CSharpier",
  "CSharpier speed",
  "tidy is faster by",
];
let versions = [
  "tidy at the commit above",
  `CSharpier ${reference.csharpier}`,
  `.NET ${reference.runtime}`,
];
await record(
  "format/csharp-memory.md",
  "Formatters: C#, in memory",
  [{ summary, head, rows }],
  versions,
);
