//! Formats C# files that are already in memory with tidy, with no process to start and no files to read or write: what
//! `bench/csharp/csharpier` does for CSharpier, so the two compare formatter to formatter.
//!
//!   csharp-bench <paths...> [--runs <n>] [--threads <n,...>]
//!
//! It reads every `.cs` file under the paths, formats them all once to warm up, and then, for each count of threads,
//! formats them `--runs` times. Each worker takes the next file and keeps one `csharp::Formatter`, as `tidy check`
//! does. It prints a line of JSON: the files, their bytes, how many tidy rejects, and the best and median time of
//! each count of threads, in milliseconds.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use tidy::csharp::{Formatter, Options};

fn main() {
  let mut args: Vec<String> = std::env::args().skip(1).collect();
  let mut option = |name: &str| {
    let at = args.iter().position(|arg| arg == name)?;
    args.drain(at..at + 2).nth(1)
  };
  let runs = option("--runs").and_then(|it| it.parse().ok()).unwrap_or(5usize);
  let threads: Vec<usize> = match option("--threads") {
    Some(list) => list.split(',').filter_map(|it| it.parse().ok()).collect(),
    None => vec![1, std::thread::available_parallelism().map_or(1, |count| count.get())],
  };
  let mut texts = Vec::new();
  for arg in &args {
    read(Path::new(arg), &mut texts);
  }
  let bytes: usize = texts.iter().map(String::len).sum();
  let options = Options::default();
  let rejects = pass(&texts, &options, 1);
  let mut results = Vec::new();
  for &count in &threads {
    let mut times: Vec<f64> = (0..runs)
      .map(|_| {
        let start = Instant::now();
        pass(&texts, &options, count);
        start.elapsed().as_secs_f64() * 1000.0
      })
      .collect();
    times.sort_by(f64::total_cmp);
    results.push(serde_json::json!({
      "threads": count,
      "best": times[0],
      "median": times[times.len() / 2],
    }));
  }
  let report = serde_json::json!({
    "files": texts.len(),
    "bytes": bytes,
    "rejects": rejects,
    "results": results,
  });
  println!("{report}");
}

/// Formats every text once on `threads` workers, and returns how many failed to format.
fn pass(texts: &[String], options: &Options, threads: usize) -> usize {
  let next = AtomicUsize::new(0);
  let rejects = AtomicUsize::new(0);
  std::thread::scope(|scope| {
    for _ in 0..threads.clamp(1, texts.len().max(1)) {
      scope.spawn(|| {
        let mut formatter = Formatter::default();
        while let Some(text) = texts.get(next.fetch_add(1, Ordering::Relaxed)) {
          if std::hint::black_box(formatter.format(text, options)).is_err() {
            rejects.fetch_add(1, Ordering::Relaxed);
          }
        }
      });
    }
  });
  rejects.into_inner()
}

/// Reads the `.cs` files under `path`, in a stable order.
fn read(path: &Path, texts: &mut Vec<String>) {
  if path.is_file() {
    if path.extension().is_some_and(|it| it == "cs")
      && let Ok(text) = std::fs::read_to_string(path)
    {
      texts.push(text);
    }
    return;
  }
  let Ok(entries) = std::fs::read_dir(path) else { return };
  let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
  paths.sort();
  for path in paths {
    read(&path, texts);
  }
}
