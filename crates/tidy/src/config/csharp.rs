//! CSharpier 1.4.2's project options and ignore files. These apply only to C#.

use super::{Listing, describe, flag, number, text};
use crate::csharp::Options;
use crate::{Eol, Language};
#[cfg(feature = "walk")]
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use rustc_hash::FxHashMap;
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub(super) const NAMES: [&str; 4] =
  [".csharpierrc", ".csharpierrc.json", ".csharpierrc.yaml", ".csharpierrc.yml"];

#[derive(Clone, Default)]
pub(super) struct Folder {
  pub(super) config: Option<Arc<Path>>,
  #[cfg(feature = "walk")]
  pub(super) ignore: Option<Arc<Path>>,
  #[cfg(feature = "walk")]
  gitignores: Option<Arc<GitignoreNode>>,
}

#[cfg(feature = "walk")]
struct GitignoreNode {
  file: PathBuf,
  parent: Option<Arc<GitignoreNode>>,
}

impl Folder {
  pub(super) fn enter(dir: &Path, parent: &Self, listing: Listing) -> Self {
    let mut folder = parent.clone();
    if let Some((_, name)) =
      NAMES.iter().enumerate().find(|(index, _)| listing.csharp_configs & (1 << index) != 0)
    {
      folder.config = Some(Arc::from(dir.join(name)));
    }
    #[cfg(feature = "walk")]
    {
      if listing.csharp_ignore {
        folder.ignore = Some(Arc::from(dir.join(".csharpierignore")));
      }
      if listing.git {
        folder.gitignores = None;
      }
      if listing.gitignore {
        folder.gitignores =
          Some(Arc::new(GitignoreNode { file: dir.join(".gitignore"), parent: folder.gitignores }));
      }
    }
    folder
  }
}

type Cached<T> = Mutex<FxHashMap<PathBuf, Result<Arc<T>, String>>>;

#[derive(Default)]
pub(super) struct Files {
  configs: Cached<Project>,
  #[cfg(feature = "walk")]
  ignores: Cached<Gitignore>,
}

fn cached<T>(
  cache: &Cached<T>,
  path: &Path,
  read: impl FnOnce() -> Result<T, String>,
) -> Result<Arc<T>, String> {
  if let Some(found) = cache.lock().unwrap_or_else(PoisonError::into_inner).get(path) {
    return found.clone();
  }
  let loaded = read().map(Arc::new);
  let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
  cache.entry(path.to_owned()).or_insert(loaded).clone()
}

impl Files {
  pub(super) fn has_overrides(&self, config: &Path, shown: impl Fn(&Path) -> PathBuf) -> bool {
    // Return true on parse errors so the formatting callback reports them.
    match cached(&self.configs, config, || Project::read(config, &shown(config))) {
      Ok(project) => !project.overrides.is_empty(),
      Err(_) => true,
    }
  }

  pub(super) fn options(
    &self,
    folder: &Folder,
    path: &Path,
    properties: &HashMap<&str, String>,
    shown: impl Fn(&Path) -> PathBuf,
  ) -> Result<Option<Options>, String> {
    match &folder.config {
      Some(config) => {
        Ok(cached(&self.configs, config, || Project::read(config, &shown(config)))?.options(path))
      }
      None => {
        let formatter = properties.get("csharpier_formatter");
        if formatter.is_some_and(|it| !it.eq_ignore_ascii_case("csharp")) {
          return Ok(None);
        }
        if formatter.is_none() && !is_csharp(path) {
          return Ok(None);
        }
        Ok(Some(editor_options(properties)))
      }
    }
  }

  #[cfg(feature = "walk")]
  fn ignore_rules(
    &self,
    file: &Path,
    shown: &impl Fn(&Path) -> PathBuf,
  ) -> Result<Arc<Gitignore>, String> {
    cached(&self.ignores, file, || {
      let dir = file.parent().unwrap_or(Path::new("/"));
      let mut builder = defaults(dir)?;
      if let Some(error) = builder.add(file) {
        return Err(format!("{}: {error}", shown(file).display()));
      }
      builder.build().map_err(|error| format!("{}: {error}", shown(file).display()))
    })
  }

  #[cfg(feature = "walk")]
  pub(super) fn ignored(
    &self,
    folder: &Folder,
    path: &Path,
    directory: bool,
    gitignore: bool,
    shown: impl Fn(&Path) -> PathBuf,
  ) -> Result<bool, String> {
    if !directory && crate::csharp::is_generated_path(&path.to_string_lossy()) {
      return Ok(true);
    }
    if let Some(file) = &folder.ignore {
      let rules = self.ignore_rules(file, &shown)?;
      if let Some(ignored) = match_ignore(&rules, path, directory) {
        return Ok(ignored);
      }
    }
    if gitignore {
      let mut current = folder.gitignores.as_deref();
      while let Some(node) = current {
        let rules = self.ignore_rules(&node.file, &shown)?;
        if let Some(ignored) = match_ignore(&rules, path, directory) {
          return Ok(ignored);
        }
        current = node.parent.as_deref();
      }
    }
    Ok(is_default_ignored_path(path))
  }

  /// Whether the nearest `.csharpierignore` explicitly re-includes a gitignored entry.
  #[cfg(feature = "walk")]
  pub(super) fn unignored(
    &self,
    folder: &Folder,
    path: &Path,
    directory: bool,
    shown: impl Fn(&Path) -> PathBuf,
  ) -> Result<bool, String> {
    let Some(file) = &folder.ignore else {
      return Ok(false);
    };
    if !directory && crate::csharp::is_generated_path(&path.to_string_lossy()) {
      return Ok(false);
    }
    let rules = self.ignore_rules(file, &shown)?;
    Ok(match_ignore(&rules, path, directory) == Some(false))
  }
}

#[cfg(feature = "walk")]
pub(super) fn is_default_ignored_path(path: &Path) -> bool {
  path
    .components()
    .any(|part| matches!(part.as_os_str().to_str(), Some("bin" | "obj" | "node_modules" | ".git")))
}

#[cfg(feature = "walk")]
fn match_ignore(rules: &Gitignore, path: &Path, directory: bool) -> Option<bool> {
  // CSharpier tests parent directories before the file, so a file negation cannot undo an ignored parent.
  for parent in path.ancestors().skip(1).take_while(|parent| *parent != rules.path()) {
    if rules.matched(parent, true).is_ignore() {
      return Some(true);
    }
  }
  let matched = rules.matched_path_or_any_parents(path, directory);
  (!matched.is_none()).then(|| matched.is_ignore())
}

#[cfg(feature = "walk")]
fn defaults(dir: &Path) -> Result<GitignoreBuilder, String> {
  let mut builder = GitignoreBuilder::new(dir);
  for pattern in ["**/bin", "**/obj", "**/node_modules", "**/.git"] {
    builder.add_line(None, pattern).map_err(|error| error.to_string())?;
  }
  Ok(builder)
}

fn is_csharp(path: &Path) -> bool {
  path.to_str().is_some_and(|path| {
    Language::file(path) == Some(Language::Csharp) || crate::csharp::is_generated_path(path)
  })
}

fn editor_options(properties: &HashMap<&str, String>) -> Options {
  let get = |key| properties.get(key).map(String::as_str);
  let number = |key| get(key).and_then(|it| it.parse::<usize>().ok());
  let mut options = Options { tabs: get("indent_style") == Some("tab"), ..Options::default() };
  let indent = match get("indent_size") {
    Some("tab") => number("tab_width"),
    _ => number("indent_size"),
  };
  options.tab_width =
    if options.tabs { number("tab_width").or(indent) } else { indent }.unwrap_or(options.tab_width);
  if let Some(width) = number("max_line_length").filter(|&width| width > 0) {
    options.width = width;
  }
  options.eol = match get("end_of_line") {
    Some("lf") => Some(Eol::Lf),
    Some("crlf") => Some(Eol::Crlf),
    _ => None,
  };
  options
}

struct Project {
  directory: PathBuf,
  options: Options,
  overrides: Vec<Override>,
}

struct Override {
  files: Glob,
  options: Option<Options>,
}

impl Project {
  fn read(path: &Path, name: &Path) -> Result<Self, String> {
    let source =
      std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", name.display()))?;
    let source = crate::without_bom(&source).1;
    let parse = || -> Result<Self, String> {
      let json = source.trim_start().starts_with('{');
      let value = if json {
        serde_json::from_str(source).map_err(|error| error.to_string())?
      } else {
        crate::yaml::value(source).map_err(|error| describe(source, error))?
      };
      if value.is_null() || source.trim().is_empty() {
        return Ok(Self {
          directory: path.parent().unwrap().to_owned(),
          options: Options::default(),
          overrides: Vec::new(),
        });
      }
      let object = object(&value)?;
      let options = printer_options(object, json)?;
      let mut overrides = Vec::new();
      if let Some(value) = field(object, "overrides", json) {
        for value in value.as_array().ok_or("`overrides` must be an array")? {
          let object = self::object(value)?;
          let pattern = field(object, "files", json)
            .map(|value| text(value, "files"))
            .transpose()?
            .unwrap_or("");
          let files = Glob::new(pattern);
          let formatter =
            field(object, "formatter", json).map(|value| text(value, "formatter")).transpose()?;
          let options = formatter
            .is_some_and(|it| it.eq_ignore_ascii_case("csharp"))
            .then(|| printer_options(object, json))
            .transpose()?;
          overrides.push(Override { files, options });
        }
      }
      Ok(Self { directory: path.parent().unwrap().to_owned(), options, overrides })
    };
    parse().map_err(|error| format!("{}: {error}", name.display()))
  }

  fn options(&self, path: &Path) -> Option<Options> {
    if !self.overrides.is_empty() {
      let relative = path.strip_prefix(&self.directory).unwrap_or(path).to_string_lossy();
      let normalized = match relative.contains('\\') {
        true => Cow::Owned(relative.replace('\\', "/")),
        false => relative,
      };
      if let Some(over) = self.overrides.iter().rev().find(|it| it.files.is_match(&normalized)) {
        return over.options.clone();
      }
    }
    is_csharp(path).then(|| self.options.clone())
  }
}

fn object(value: &Value) -> Result<&Map<String, Value>, String> {
  value.as_object().ok_or_else(|| "the config must be an object".into())
}

fn field<'a>(object: &'a Map<String, Value>, name: &str, json: bool) -> Option<&'a Value> {
  object
    .iter()
    .find(|(key, _)| if json { key.eq_ignore_ascii_case(name) } else { *key == name })
    .map(|(_, value)| value)
}

fn key_matches(key: &str, target: &str, json: bool) -> bool {
  if json { key.eq_ignore_ascii_case(target) } else { key == target }
}

fn printer_options(object: &Map<String, Value>, json: bool) -> Result<Options, String> {
  let mut options = Options::default();
  for (name, value) in object {
    if key_matches(name, "printWidth", json) {
      if !value.is_null() {
        options.width = number(value, "printWidth")?;
      }
    } else if key_matches(name, "indentSize", json) {
      if !value.is_null() {
        options.tab_width = number(value, "indentSize")?;
      }
    } else if key_matches(name, "useTabs", json) {
      options.tabs = flag(value, "useTabs")?;
    } else if key_matches(name, "endOfLine", json) {
      let eol = text(value, "endOfLine")?;
      options.eol = if eol.eq_ignore_ascii_case("auto") {
        None
      } else if eol.eq_ignore_ascii_case("lf") {
        Some(Eol::Lf)
      } else if eol.eq_ignore_ascii_case("crlf") {
        Some(Eol::Crlf)
      } else {
        return Err("`endOfLine` must be \"auto\", \"lf\" or \"crlf\"".into());
      };
    }
  }
  Ok(options)
}

/// Glob matcher for `.csharpierrc` `overrides[].files` (`*`, `**`, `?`, `[...]`, `{a,b}`).
struct Glob {
  patterns: Vec<String>,
}

impl Glob {
  fn new(pattern: &str) -> Self {
    let pattern = pattern.replace('\\', "/");
    if pattern.is_empty() {
      return Self { patterns: Vec::new() };
    }
    let pattern = if !pattern.contains('/') {
      format!("**/{pattern}")
    } else {
      pattern.trim_start_matches('/').to_owned()
    };
    let mut patterns = Vec::new();
    expand_braces(&pattern, &mut patterns, 256);
    Self { patterns }
  }

  fn is_match(&self, path: &str) -> bool {
    self.patterns.iter().any(|pattern| match_glob(pattern, path))
  }
}

/// Expands top-level `{a,b}` brace groups (including nested ones) into plain glob patterns.
fn expand_braces(pattern: &str, out: &mut Vec<String>, limit: usize) {
  if out.len() >= limit {
    return;
  }
  let bytes = pattern.as_bytes();
  let mut open = None;
  let mut depth = 0usize;
  let mut parts = Vec::new();
  let mut start = 0;
  let mut close = None;
  for (i, &b) in bytes.iter().enumerate() {
    match b {
      b'{' => {
        if depth == 0 {
          open = Some(i);
          start = i + 1;
        }
        depth += 1;
      }
      b',' if depth == 1 => {
        parts.push(&pattern[start..i]);
        start = i + 1;
      }
      b'}' if depth > 0 => {
        depth -= 1;
        if depth == 0 {
          parts.push(&pattern[start..i]);
          close = Some(i);
          break;
        }
      }
      _ => {}
    }
  }
  let (Some(open), Some(close)) = (open, close) else {
    out.push(pattern.to_owned());
    return;
  };
  let prefix = &pattern[..open];
  let suffix = &pattern[close + 1..];
  for part in parts {
    let combined = format!("{prefix}{part}{suffix}");
    expand_braces(&combined, out, limit);
    if out.len() >= limit {
      break;
    }
  }
}

/// Matches a brace-free glob pattern against a `/`-separated path in O(n*m) worst-case time.
fn match_glob(pattern: &str, text: &str) -> bool {
  let (pb, tb) = (pattern.as_bytes(), text.as_bytes());
  let (mut pi, mut ti) = (0, 0);
  // Saved backtrack positions: (pattern_index, text_index, slash_only_advance).
  let mut star: Option<(usize, usize)> = None;
  let mut globstar: Option<(usize, usize, bool)> = None;

  loop {
    if pi < pb.len() {
      if pb[pi] == b'*' {
        if pb.get(pi + 1) == Some(&b'*') {
          let mut next = pi + 2;
          while pb.get(next) == Some(&b'*') {
            next += 1;
          }
          let slash = pb.get(next) == Some(&b'/');
          if slash {
            next += 1;
          }
          globstar = Some((next, ti, slash));
          star = None;
          pi = next;
          continue;
        }
        pi += 1;
        star = Some((pi, ti));
        continue;
      }
      if ti < tb.len() {
        if pb[pi] == b'?' {
          if tb[ti] != b'/' {
            pi += 1;
            ti += char_len(text, ti);
            continue;
          }
        } else if pb[pi] == b'['
          && let Some((matched, next_pi)) = match_class(pattern, pi, text, ti)
        {
          if matched {
            pi = next_pi;
            ti += char_len(text, ti);
            continue;
          }
        } else if pb[pi] == tb[ti] {
          pi += 1;
          ti += 1;
          continue;
        }
      }
    } else if ti == tb.len() {
      return true;
    }

    if let Some((star_pi, star_ti)) = star
      && star_ti < tb.len()
      && tb[star_ti] != b'/'
    {
      let next_ti = star_ti + char_len(text, star_ti);
      star = Some((star_pi, next_ti));
      pi = star_pi;
      ti = next_ti;
      continue;
    }
    if let Some((gs_pi, gs_ti, slash)) = globstar
      && gs_ti < tb.len()
    {
      let next_ti = if slash {
        match memchr::memchr(b'/', &tb[gs_ti..]) {
          Some(offset) => gs_ti + offset + 1,
          None => return false,
        }
      } else {
        gs_ti + char_len(text, gs_ti)
      };
      globstar = Some((gs_pi, next_ti, slash));
      star = None;
      pi = gs_pi;
      ti = next_ti;
      continue;
    }
    return false;
  }
}

fn char_len(text: &str, index: usize) -> usize {
  text[index..].chars().next().map_or(1, char::len_utf8)
}

fn match_class(pattern: &str, pi: usize, text: &str, ti: usize) -> Option<(bool, usize)> {
  let ch = text[ti..].chars().next()?;
  if ch == '/' {
    return Some((false, pi));
  }
  let rest = &pattern[pi + 1..];
  let (negated, rest, offset) = match rest.as_bytes().first() {
    Some(b'!' | b'^') => (true, &rest[1..], pi + 2),
    _ => (false, rest, pi + 1),
  };
  let close = rest.find(']')?;
  let body = &rest[..close];
  let mut chars = body.chars().peekable();
  let mut found = false;
  while let Some(a) = chars.next() {
    if chars.peek() == Some(&'-') {
      let mut lookahead = chars.clone();
      lookahead.next();
      if let Some(b) = lookahead.next() {
        chars = lookahead;
        if a <= ch && ch <= b {
          found = true;
        }
        continue;
      }
    }
    if ch == a {
      found = true;
    }
  }
  Some((found != negated, offset + close + 1))
}

#[cfg(test)]
mod tests {
  use super::Glob;

  #[test]
  fn matches_override_globs() {
    let g = Glob::new("tests/**/*.{cs,csx}");
    assert!(g.is_match("tests/a.cs"));
    assert!(g.is_match("tests/sub/a.csx"));
    assert!(g.is_match("tests/sub/deep/a.cs"));
    assert!(!g.is_match("src/a.cs"));
    assert!(!g.is_match("tests/a.txt"));

    let g = Glob::new("*.{cs,cst}");
    assert!(g.is_match("a.cs"));
    assert!(g.is_match("nested/a.cst"));
    assert!(!g.is_match("nested/a.txt"));

    let g = Glob::new("/src/*.cs");
    assert!(g.is_match("src/a.cs"));
    assert!(!g.is_match("src/deeper/a.cs"));

    let g = Glob::new("foo/[a-c]?.cs");
    assert!(g.is_match("foo/bx.cs"));
    assert!(!g.is_match("foo/dx.cs"));
    assert!(!g.is_match("foo/b/.cs"));

    let g = Glob::new("foo/[!a].cs");
    assert!(g.is_match("foo/b.cs"));
    assert!(!g.is_match("foo/a.cs"));

    let g = Glob::new("");
    assert!(!g.is_match("a.cs"));
  }
}
