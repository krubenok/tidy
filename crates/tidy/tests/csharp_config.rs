#![cfg(all(feature = "config", feature = "csharp"))]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use tidy::config::{Config, Resolver};
use tidy::{Eol, Language};

struct Folder(PathBuf);

impl Folder {
  fn new(files: &[(&str, &str)]) -> Self {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
      "tidy-csharp-config-{}-{}",
      std::process::id(),
      NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let folder = Self(path);
    folder.write(".editorconfig", "root = true\n");
    for (name, text) in files {
      folder.write(name, text);
    }
    folder
  }

  fn write(&self, name: &str, text: &str) {
    let path = self.path(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
  }

  fn path(&self, name: &str) -> PathBuf {
    self.0.join(name)
  }

  fn options(&self, path: &str) -> tidy::csharp::Options {
    Resolver::default().options(&self.path(path)).unwrap().csharp
  }
}

impl Drop for Folder {
  fn drop(&mut self) {
    std::fs::remove_dir_all(&self.0).unwrap();
  }
}

#[test]
fn reads_all_names_and_detects_json_or_yaml_by_content() {
  for name in [".csharpierrc", ".csharpierrc.json", ".csharpierrc.yaml", ".csharpierrc.yml"] {
    for text in [
      r#"{"PrintWidth":72,"IndentSize":3,"UseTabs":true,"EndOfLine":"CRLF","unknown":true}"#,
      "\u{feff}{\"PrintWidth\":72,\"IndentSize\":3,\"UseTabs\":true,\"EndOfLine\":\"CRLF\"}",
      "printWidth: 72\nindentSize: 3\nuseTabs: true\nendOfLine: CRLF\nunknown: true\n",
    ] {
      let folder = Folder::new(&[(name, text)]);
      let options = folder.options("src/Program.cs");
      assert_eq!(
        (options.width, options.tab_width, options.tabs, options.eol),
        (72, 3, true, Some(Eol::Crlf)),
        "{name}: {text}"
      );
    }
  }
}

#[test]
fn nearest_config_replaces_parent_and_suppresses_even_nearer_editorconfig() {
  let folder = Folder::new(&[
    (".csharpierrc", r#"{"indentSize":3,"useTabs":true,"printWidth":72}"#),
    ("nested/.csharpierrc.yml", "indentSize: 2\n"),
    ("nested/deep/.editorconfig", "[*.cs]\nindent_size = 8\nmax_line_length = 40\n"),
  ]);
  assert_eq!(folder.options("Program.cs").width, 72);
  let options = folder.options("nested/deep/Program.cs");
  assert_eq!((options.width, options.tab_width, options.tabs), (100, 2, false));
  assert_eq!(options.eol, None);

  let names = Folder::new(&[
    (".csharpierrc", "indentSize: 1"),
    (".csharpierrc.json", r#"{"indentSize":2}"#),
    (".csharpierrc.yaml", "indentSize: 3"),
    (".csharpierrc.yml", "indentSize: 4"),
  ]);
  assert_eq!(names.options("a.cs").tab_width, 1);
}

#[test]
fn last_override_replaces_options_and_globs_are_relative_to_config() {
  let folder = Folder::new(&[(
    ".csharpierrc",
    r#"{
    "printWidth": 60, "useTabs": true, "indentSize": 8, "endOfLine": "crlf",
    "overrides": [
      {"files": "*.{cs,cst}", "formatter": "CSHARP", "indentSize": 2},
      {"files": "/src/*.cs", "formatter": "csharp", "printWidth": 40},
      {"files": "skip.cs"}
    ]
  }"#,
  )]);
  let options = folder.options("nested/a.cst");
  assert_eq!((options.width, options.tab_width, options.tabs, options.eol), (100, 2, false, None));
  assert_eq!(folder.options("src/a.cs").width, 40);
  assert_eq!(folder.options("src/deeper/a.cs").width, 100);
  let resolver = Resolver::default();
  assert_eq!(
    resolver.csharp_language(&folder.path("nested/a.cst")).unwrap(),
    Some(Language::Csharp)
  );
  assert_eq!(resolver.csharp_language(&folder.path("src/skip.cs")).unwrap(), None);
  assert_eq!(resolver.csharp_language(&folder.path("a.txt")).unwrap(), None);

  let yaml = Folder::new(&[(
    ".csharpierrc",
    "overrides:\n  - files: '**/*.cst'\n    formatter: csharp\n    indentSize: 2\n",
  )]);
  assert_eq!(yaml.options("nested/a.cst").tab_width, 2);
}

#[test]
fn editorconfig_inherits_sections_and_uses_csharpier_defaults() {
  let folder = Folder::new(&[
    (
      ".editorconfig",
      "root = true\n[*.{cs,csx}]\nindent_style = tab\nindent_size = 2\nmax_line_length = 70\nend_of_line = crlf\n",
    ),
    (
      "nested/.editorconfig",
      "[*.cs]\ntab_width = 3\n[reset.cs]\nindent_size = unset\ntab_width = unset\nmax_line_length = off\nend_of_line = cr\n[space.cs]\nindent_style = space\nindent_size = tab\n",
    ),
    ("root/.editorconfig", "root = true\n[*.cs]\nindent_size = 5\n"),
  ]);
  let base = folder.options("a.cs");
  assert_eq!((base.tab_width, base.tabs, base.width, base.eol), (2, true, 70, Some(Eol::Crlf)));
  assert_eq!(folder.options("a.csx").tab_width, 2);
  assert_eq!(folder.options("nested/a.cs").tab_width, 3);
  let reset = folder.options("nested/reset.cs");
  assert_eq!((reset.tab_width, reset.width, reset.eol), (4, 100, None));
  let space = folder.options("nested/space.cs");
  assert_eq!((space.tabs, space.tab_width), (false, 3));
  let root = folder.options("root/a.cs");
  assert_eq!((root.tab_width, root.tabs, root.width, root.eol), (5, false, 100, None));

  let custom = Folder::new(&[(
    ".editorconfig",
    "root = true\n[*.cst]\ncsharpier_formatter = csharp\nindent_size = 2\n",
  )]);
  assert_eq!(
    Resolver::default().csharp_language(&custom.path("src/a.cst")).unwrap(),
    Some(Language::Csharp)
  );
}

#[test]
fn tidy_shared_and_csharp_settings_override_project_config_without_affecting_other_languages() {
  let folder = Folder::new(&[
    (".editorconfig", "root = true\n[*]\nindent_size = 7\nend_of_line = lf\n"),
    (".csharpierrc", "indentSize: 3\nprintWidth: 60\nuseTabs: true\n"),
    ("tidy.toml", "width = 90\n[csharp]\nindent = 2\neol = 'crlf'\n"),
  ]);
  let options = Resolver::default().options(&folder.path("a.cs")).unwrap();
  assert_eq!(
    (options.csharp.tab_width, options.csharp.width, options.csharp.tabs, options.csharp.eol),
    (2, 90, true, Some(Eol::Crlf))
  );
  let other = Resolver::default().options(&folder.path("a.html")).unwrap();
  assert_eq!((other.html.tab_width, other.html.width, other.html.eol), (7, 90, Eol::Lf));
  let fixed = Resolver::fixed(Config::json(r#"{"csharp":{"indent":6}}"#).unwrap());
  assert_eq!(fixed.options(&folder.path("a.cs")).unwrap().csharp.tab_width, 6);
}

#[test]
fn listings_preserve_config_discovery_and_invalid_configs_report_their_path() {
  let folder = Folder::new(&[(".csharpierrc.yml", "indentSize: 2\n")]);
  let resolver = Resolver::default();
  resolver.listing(&folder.0, [std::ffi::OsStr::new(".csharpierrc.yml")]);
  assert_eq!(resolver.options(&folder.path("a.cs")).unwrap().csharp.tab_width, 2);
  folder.write("broken/.csharpierrc", r#"{"indentSize":"two"}"#);
  let error = resolver.options(&folder.path("broken/a.cs")).unwrap_err();
  assert!(error.contains(".csharpierrc") && error.contains("indentSize"), "{error}");
  assert!(resolver.options(&folder.path("broken/a.html")).is_ok());
}

#[cfg(feature = "walk")]
#[test]
fn ignore_files_use_nearest_csharpier_file_then_gitignores_and_defaults() {
  let folder = Folder::new(&[
    (".git", "gitdir: elsewhere"),
    (".gitignore", "generated/\n*.excluded.cs\n"),
    (".csharpierignore", "!generated/\n/root.cs\n*.ignored.cs\n"),
    ("nested/.csharpierignore", "nested.cs\n"),
    ("nested/.gitignore", "!keep.excluded.cs\n"),
  ]);
  let resolver = Resolver::default();
  let ignored = |path| resolver.csharp_ignored(&folder.path(path), false, true).unwrap();
  assert!(!ignored("generated/a.cs"));
  assert!(ignored("root.cs"));
  assert!(!ignored("nested/root.cs"));
  assert!(ignored("a.ignored.cs"));
  assert!(!ignored("nested/a.ignored.cs"));
  assert!(ignored("nested/nested.cs"));
  assert!(ignored("nested/a.excluded.cs"));
  assert!(!ignored("nested/keep.excluded.cs"));
  for path in [
    "bin/a.cs",
    "obj/a.cs",
    "nested/node_modules/a.cs",
    ".git/a.cs",
    "a.g.cs",
    "a.g.i.cs",
    "a.designer.cs",
    "a.generated.cs",
    "TemporaryGeneratedFile_123.cs",
  ] {
    assert!(ignored(path), "{path}");
  }
  assert!(!resolver.csharp_ignored(&folder.path("a.excluded.cs"), false, false).unwrap());
  assert!(resolver.csharp_ignored(&folder.path("a.ignored.cs"), false, false).unwrap());
}

#[cfg(feature = "walk")]
#[test]
fn ignored_parents_require_reinclusion_and_git_lookup_stops_at_worktree_boundary() {
  let folder = Folder::new(&[
    (".gitignore", "*.cs\n"),
    ("project/.git", "gitdir: elsewhere"),
    ("project/.csharpierignore", "excluded/\n!excluded/keep.cs\n!bin/\n"),
  ]);
  let resolver = Resolver::default();
  let ignored = |path| resolver.csharp_ignored(&folder.path(path), false, true).unwrap();
  assert!(!ignored("project/a.cs"));
  assert!(ignored("project/excluded/keep.cs"));
  assert!(!ignored("project/bin/a.cs"));
}

#[cfg(feature = "cli")]
mod cli {
  use super::*;
  use std::io::Write;
  use std::path::Path;
  use std::process::{Command, Stdio};

  const INPUT: &str = "class A{void M(){}}\n";
  const TWO: &str = "class A\n{\n  void M() { }\n}\n";

  fn stdin(folder: &Path, args: &[&str]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tidy"))
      .current_dir(folder)
      .args(args)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();
    child.stdin.take().unwrap().write_all(INPUT.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
  }

  #[test]
  fn stdin_paths_use_config_overrides_ignores_and_flags() {
    let folder = Folder::new(&[
      (
        ".csharpierrc",
        "indentSize: 2\noverrides:\n  - files: '*.{cst,csx}'\n    formatter: csharp\n    indentSize: 2\n",
      ),
      (".csharpierignore", "skip.cs\n"),
    ]);
    for path in ["a.cs", "a.csx", "nested/a.cst"] {
      let output = stdin(&folder.0, &["up", &format!("--stdin={path}")]);
      assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
      assert_eq!(String::from_utf8_lossy(&output.stdout), TWO);
    }
    let output = stdin(&folder.0, &["up", "--stdin=skip.cs"]);
    assert_eq!(output.stdout, INPUT.as_bytes());
    let output = stdin(&folder.0, &["up", "--stdin=a.cs", "--indent", "3"]);
    assert_eq!(String::from_utf8_lossy(&output.stdout), TWO.replace("  void", "   void"));
    let output = stdin(&folder.0, &["up", "--stdin=a.cs", "--no-config"]);
    assert_eq!(String::from_utf8_lossy(&output.stdout), TWO.replace("  void", "    void"));
  }

  #[test]
  fn walk_and_explicit_paths_honor_ignores_without_changing_other_languages() {
    let folder = Folder::new(&[
      (".git", "gitdir: elsewhere"),
      (".gitignore", "generated/\n"),
      (".csharpierignore", "!generated/\nskip.cs\n"),
      (
        ".csharpierrc",
        "indentSize: 2\noverrides:\n  - files: '*.cst'\n    formatter: csharp\n    indentSize: 2\n",
      ),
      ("generated/a.cs", INPUT),
      ("generated/a.css", "a{color:red}"),
      ("generated/.gitignore", "!a.css\n"),
      ("obj/a.cs", INPUT),
      ("bin/a.cs", INPUT),
      ("bin/a.css", "a{color:red}"),
      ("skip.cs", INPUT),
      ("a.g.cs", INPUT),
      ("comment.cs", "// <auto-generated/>\nclass A{ }\n"),
      ("src/a.cst", INPUT),
    ]);
    std::fs::write(folder.path("invalid.g.cs"), [0xff]).unwrap();
    std::fs::write(folder.path("skip.cs"), [0xff]).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_tidy"))
      .args(["up", ".", "--threads", "1"])
      .current_dir(&folder.0)
      .output()
      .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    for path in ["generated/a.cs", "src/a.cst"] {
      assert_eq!(std::fs::read_to_string(folder.path(path)).unwrap(), TWO, "{path}");
    }
    for path in ["obj/a.cs", "bin/a.cs", "a.g.cs"] {
      assert_eq!(std::fs::read_to_string(folder.path(path)).unwrap(), INPUT, "{path}");
    }
    assert_eq!(std::fs::read_to_string(folder.path("generated/a.css")).unwrap(), "a{color:red}");
    assert_eq!(
      std::fs::read_to_string(folder.path("bin/a.css")).unwrap(),
      "a {\n  color: red;\n}\n"
    );
    assert_eq!(
      std::fs::read_to_string(folder.path("comment.cs")).unwrap(),
      "// <auto-generated/>\nclass A{ }\n"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_tidy"))
      .args(["up", "skip.cs", "obj/a.cs", "a.g.cs"])
      .current_dir(&folder.0)
      .output()
      .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(std::fs::read(folder.path("skip.cs")).unwrap(), [0xff]);
    assert_eq!(std::fs::read(folder.path("invalid.g.cs")).unwrap(), [0xff]);
  }

  #[test]
  fn git_info_exclude_is_not_unignored_without_csharpierignore() {
    let folder = Folder::new(&[
      (".git/info/exclude", "excluded/\n"),
      ("excluded/a.cs", INPUT),
      ("excluded/a.css", "a{color:red}"),
      ("src/a.cs", INPUT),
    ]);
    let output = Command::new(env!("CARGO_BIN_EXE_tidy"))
      .args(["up", ".", "--threads", "1"])
      .current_dir(&folder.0)
      .output()
      .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(std::fs::read_to_string(folder.path("excluded/a.cs")).unwrap(), INPUT);
    assert_eq!(std::fs::read_to_string(folder.path("excluded/a.css")).unwrap(), "a{color:red}");
    assert_ne!(std::fs::read_to_string(folder.path("src/a.cs")).unwrap(), INPUT);
  }
}
