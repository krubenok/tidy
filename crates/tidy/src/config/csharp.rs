//! CSharpier 1.4.2's project options and ignore files. These apply only to C#.

use super::{Listing, describe, flag, number, text};
use crate::csharp::Options;
use crate::{Eol, Language};
use globset::{GlobBuilder, GlobMatcher};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use rustc_hash::FxHashMap;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub(super) const NAMES: [&str; 4] =
  [".csharpierrc", ".csharpierrc.json", ".csharpierrc.yaml", ".csharpierrc.yml"];

#[derive(Clone, Default)]
pub(super) struct Folder {
  config: Option<PathBuf>,
  ignore: Option<PathBuf>,
  gitignores: Vec<PathBuf>,
}

impl Folder {
  pub(super) fn enter(dir: &Path, parent: &Self, listing: Listing) -> Self {
    let mut folder = parent.clone();
    if let Some((_, name)) =
      NAMES.iter().enumerate().find(|(index, _)| listing.csharp_configs & (1 << index) != 0)
    {
      folder.config = Some(dir.join(name));
    }
    if listing.csharp_ignore {
      folder.ignore = Some(dir.join(".csharpierignore"));
    }
    if dir.join(".git").exists() {
      folder.gitignores.clear();
    }
    if listing.gitignore {
      folder.gitignores.push(dir.join(".gitignore"));
    }
    folder
  }
}

type Cached<T> = Mutex<FxHashMap<PathBuf, Result<Arc<T>, String>>>;

#[derive(Default)]
pub(super) struct Files {
  configs: Cached<Project>,
  ignores: Cached<Gitignore>,
}

fn cached<T>(
  cache: &Cached<T>,
  path: &Path,
  read: impl FnOnce() -> Result<T, String>,
) -> Result<Arc<T>, String> {
  let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
  cache.entry(path.to_owned()).or_insert_with(|| read().map(Arc::new)).clone()
}

impl Files {
  pub(super) fn options(
    &self,
    folder: &Folder,
    path: &Path,
    properties: &HashMap<&str, String>,
  ) -> Result<Option<Options>, String> {
    match &folder.config {
      Some(config) => Ok(cached(&self.configs, config, || Project::read(config))?.options(path)),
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

  pub(super) fn ignored(
    &self,
    folder: &Folder,
    path: &Path,
    directory: bool,
    gitignore: bool,
  ) -> Result<bool, String> {
    if !directory && crate::csharp::is_generated_path(&path.to_string_lossy()) {
      return Ok(true);
    }
    let rules = |file: &Path| {
      cached(&self.ignores, file, || {
        let dir = file.parent().unwrap_or(Path::new("/"));
        let mut builder = defaults(dir)?;
        if let Some(error) = builder.add(file) {
          return Err(format!("{}: {error}", file.display()));
        }
        builder.build().map_err(|error| format!("{}: {error}", file.display()))
      })
    };
    if let Some(file) = &folder.ignore {
      let rules = rules(file)?;
      if let Some(ignored) = match_ignore(&rules, path, directory) {
        return Ok(ignored);
      }
    }
    if gitignore {
      for file in folder.gitignores.iter().rev() {
        let rules = rules(file)?;
        if let Some(ignored) = match_ignore(&rules, path, directory) {
          return Ok(ignored);
        }
      }
    }
    Ok(path.components().any(|part| {
      matches!(part.as_os_str().to_str(), Some("bin" | "obj" | "node_modules" | ".git"))
    }))
  }
}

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
  files: GlobMatcher,
  options: Option<Options>,
}

impl Project {
  fn read(path: &Path) -> Result<Self, String> {
    let source =
      std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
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
          let pattern = pattern.replace('\\', "/");
          let pattern = if !pattern.contains('/') {
            format!("**/{pattern}")
          } else {
            pattern.trim_start_matches('/').to_owned()
          };
          let files = GlobBuilder::new(&pattern)
            .literal_separator(true)
            .backslash_escape(false)
            .build()
            .map_err(|error| format!("`files`: {error}"))?
            .compile_matcher();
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
    parse().map_err(|error| format!("{}: {error}", path.display()))
  }

  fn options(&self, path: &Path) -> Option<Options> {
    let normalized =
      path.strip_prefix(&self.directory).unwrap_or(path).to_string_lossy().replace('\\', "/");
    if let Some(over) = self.overrides.iter().rev().find(|it| it.files.is_match(&normalized)) {
      return over.options.clone();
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

fn printer_options(object: &Map<String, Value>, json: bool) -> Result<Options, String> {
  let mut options = Options::default();
  for (name, value) in object {
    let name = if json { name.to_ascii_lowercase() } else { name.clone() };
    match name.as_str() {
      "printwidth" | "printWidth" if !value.is_null() => {
        options.width = number(value, "printWidth")?
      }
      "indentsize" | "indentSize" if !value.is_null() => {
        options.tab_width = number(value, "indentSize")?
      }
      "usetabs" | "useTabs" => options.tabs = flag(value, "useTabs")?,
      "endofline" | "endOfLine" => {
        options.eol = match text(value, "endOfLine")?.to_ascii_lowercase().as_str() {
          "auto" => None,
          "lf" => Some(Eol::Lf),
          "crlf" => Some(Eol::Crlf),
          _ => return Err("`endOfLine` must be \"auto\", \"lf\" or \"crlf\"".into()),
        };
      }
      _ => {}
    }
  }
  Ok(options)
}
