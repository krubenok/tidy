//! Compares tidy's C# parser with Roslyn 5.12.0, and its printer with CSharpier 1.4.2, with what the Roslyn oracle in
//! `roslyn/` writes. Build those first:
//!
//!   cd roslyn && dotnet run -c Release -- tree <trees> <folder>
//!   cd roslyn && dotnet run -c Release -- format <expected> --tabs=auto <folder>
//!
//! Then:
//!
//!   cargo run --release -- trees [--show=n] <trees> <folder>
//!     parses each file of <folder> that has a tree in <trees>, and compares tidy's tree with Roslyn's
//!   cargo run --release -- print [--show=n] <trees> <expected>
//!     prints each of Roslyn's trees with tidy's printer, once, and compares it with CSharpier's output
//!   cargo run --release -- fixtures [--show=n] <trees>
//!     prints Roslyn's trees of CSharpier's tests, in crates/tidy/tests/fixtures/csharp, and compares them with the
//!     tests' expected outputs
//!   cargo run --release -- files [--show=n] [--tabs=auto] <folder> <expected>
//!     formats each file of <folder> with tidy, and compares the output with CSharpier's
//!   cargo run --release -- doc <tree>
//!     prints tidy's doc of a tree, as the oracle's `doc` command prints CSharpier's
//!
//! <trees> and <expected> mirror <folder>: `a/b.cs` has `a/b.cs.tree` and `a/b.cs`.

use std::path::{Path, PathBuf};
use tidy::csharp::{Options, bench};

fn main() {
  let args: Vec<String> = std::env::args().skip(1).collect();
  let show = args
    .iter()
    .find_map(|it| it.strip_prefix("--show="))
    .and_then(|it| it.parse().ok())
    .unwrap_or(3usize);
  let tabs_auto = args.iter().any(|it| it == "--tabs=auto");
  let paths: Vec<&String> = args.iter().skip(1).filter(|it| !it.starts_with("--")).collect();
  match args.first().map(String::as_str) {
    Some("trees") => trees(Path::new(paths[0]), Path::new(paths[1]), show),
    Some("print") => print(Path::new(paths[0]), Path::new(paths[1]), show),
    Some("fixtures") => fixtures(Path::new(paths[0]), show),
    Some("files") => files(Path::new(paths[0]), Path::new(paths[1]), tabs_auto, show),
    Some("doc") => {
      let dump = std::fs::read_to_string(paths[0]).expect("a tree");
      print!("{}", bench::doc_dump(&dump).expect("a tree"));
    }
    _ => eprintln!(
      "usage: trees <trees> <folder> | print <trees> <expected> | fixtures <trees> | files <folder> <expected> | doc <tree>"
    ),
  }
}

/// The files under `dir` whose names end with `extension`, sorted.
fn walk(dir: &Path, extension: &str) -> Vec<PathBuf> {
  let mut out = Vec::new();
  let mut stack = vec![dir.to_path_buf()];
  while let Some(dir) = stack.pop() {
    let Ok(entries) = std::fs::read_dir(&dir) else { continue };
    for entry in entries.flatten() {
      let path = entry.path();
      if path.is_dir() {
        stack.push(path);
      } else if path.to_string_lossy().ends_with(extension) {
        out.push(path);
      }
    }
  }
  out.sort();
  out
}

fn read(path: &Path) -> Option<String> {
  let text = read_raw(path)?;
  Some(text.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(text))
}

/// The text of a file with its byte order mark, as the command lines read it.
fn read_raw(path: &Path) -> Option<String> {
  String::from_utf8(std::fs::read(path).ok()?).ok()
}

/// Where two texts first differ, with some lines of context.
fn diff(expected: &str, actual: &str) -> String {
  let (a, b): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), actual.lines().collect());
  let at = a.iter().zip(&b).position(|(a, b)| a != b).unwrap_or(a.len().min(b.len()));
  let from = at.saturating_sub(3);
  let mut out = String::new();
  for line in a.iter().take(at + 4).skip(from) {
    out.push_str(&format!("    - {line}\n"));
  }
  for line in b.iter().take(at + 4).skip(from) {
    out.push_str(&format!("    + {line}\n"));
  }
  format!("  line {}:\n{out}", at + 1)
}

struct Tally {
  name: &'static str,
  passed: usize,
  failed: Vec<String>,
  show: usize,
}

impl Tally {
  fn new(name: &'static str, show: usize) -> Self {
    Tally { name, passed: 0, failed: Vec::new(), show }
  }

  fn check(&mut self, path: &Path, expected: &str, actual: Result<String, String>) {
    match actual {
      Ok(actual) if actual == expected => self.passed += 1,
      Ok(actual) => {
        if self.failed.len() < self.show {
          eprintln!("{}\n{}", path.display(), diff(expected, &actual));
        }
        self.failed.push(path.display().to_string());
      }
      Err(error) => {
        if self.failed.len() < self.show {
          eprintln!("{}\n  error: {error}", path.display());
        }
        self.failed.push(path.display().to_string());
      }
    }
  }

  fn report(&self) {
    let total = self.passed + self.failed.len();
    println!("{}: {} of {total} match", self.name, self.passed);
    if !self.failed.is_empty() && self.failed.len() <= 40 {
      for path in &self.failed {
        println!("  {path}");
      }
    }
  }
}

fn trees(trees: &Path, folder: &Path, show: usize) {
  let mut tally = Tally::new("trees", show);
  for tree in walk(trees, ".tree") {
    let relative = tree.strip_prefix(trees).unwrap();
    let source = folder.join(relative.to_string_lossy().strip_suffix(".tree").unwrap());
    let (Some(expected), Some(text)) = (read(&tree), read(&source)) else { continue };
    tally.check(&source, &expected, bench::parse_dump(&text).map_err(|error| format!("{error:?}")));
  }
  // Roslyn rejects these: tidy must too.
  for error in walk(trees, ".error") {
    let relative = error.strip_prefix(trees).unwrap();
    let source = folder.join(relative.to_string_lossy().strip_suffix(".error").unwrap());
    let Some(text) = read(&source) else { continue };
    let result = match bench::parse_dump(&text) {
      Ok(_) => Err("tidy parses it, but Roslyn doesn't".to_owned()),
      Err(_) => Ok(String::new()),
    };
    tally.check(&source, "", result);
  }
  tally.report();
}

fn print(trees: &Path, expected: &Path, show: usize) {
  let mut tally = Tally::new("print", show);
  for tree in walk(trees, ".tree") {
    let relative = tree.strip_prefix(trees).unwrap();
    let output = expected.join(relative.to_string_lossy().strip_suffix(".tree").unwrap());
    let (Some(dump), Some(expected)) = (read(&tree), read(&output)) else { continue };
    let tabs = output.file_stem().is_some_and(|it| it.to_string_lossy().ends_with("_Tabs"));
    let options = Options { tabs, ..Options::default() };
    tally.check(&output, &expected, bench::print_dump(&dump, &options));
  }
  tally.report();
}

fn fixtures(trees: &Path, show: usize) {
  let fixtures =
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../crates/tidy/tests/fixtures/csharp");
  let mut tally = Tally::new("fixtures", show);
  for tree in walk(trees, ".test.tree") {
    let name =
      tree.file_name().unwrap().to_string_lossy().strip_suffix(".test.tree").unwrap().to_owned();
    let expected = fixtures.join(format!("{name}.expected.test"));
    let expected = if expected.exists() { expected } else { fixtures.join(format!("{name}.test")) };
    let (Some(dump), Some(expected_text)) = (read(&tree), read(&expected)) else { continue };
    let options = Options { tabs: name.ends_with("_Tabs"), ..Options::default() };
    tally.check(&expected, &expected_text, bench::print_dump(&dump, &options));
  }
  tally.report();
}

fn files(folder: &Path, expected: &Path, tabs_auto: bool, show: usize) {
  let mut tally = Tally::new("files", show);
  let mut sources = walk(folder, ".cs");
  sources.extend(walk(folder, ".test").into_iter().filter(|it| {
    let name = it.to_string_lossy();
    !name.ends_with(".expected.test") && !name.ends_with(".actual.test")
  }));
  for source in sources {
    let relative = source.strip_prefix(folder).unwrap();
    let output = expected.join(relative);
    let (Some(text), Some(expected)) = (read_raw(&source), read_raw(&output)) else { continue };
    let tabs =
      tabs_auto && source.file_stem().is_some_and(|it| it.to_string_lossy().ends_with("_Tabs"));
    let options = Options { tabs, ..Options::default() };
    tally.check(
      &source,
      &expected,
      tidy::csharp::format(&text, &options).map_err(|error| format!("{error:?}")),
    );
  }
  tally.report();
}
