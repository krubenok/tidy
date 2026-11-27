//! A C# parser that builds the tree Roslyn 5.12.0 builds, for code that Roslyn parses without errors: a port of
//! Roslyn's `Lexer`, `DirectiveParser` and `LanguageParser`, without their recovery from errors.
//!
//! The lexer reads the whole text first, with the trivia of its tokens in the tree and the structures of directives
//! in a tree of their own. The parser then builds the nodes, bottom up, adding each token as it eats it, and
//! appends the directives' structures after the text's tokens. Where Roslyn reports an error, the parse fails,
//! but in a speculative parse, which fails only if what it parsed is kept.

mod decls;
mod directive;
mod expressions;
mod facts;
mod lexer;
mod literals;
mod member_parts;
mod members;
mod parser;
mod patterns;
mod statements;
mod toplevel;
mod types;
mod unicode;

use super::syntax::{Elem, NONE, Tree};
use crate::Error;

/// Where the parse failed, and why.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fail {
  pub(crate) at: u32,
  pub(crate) message: &'static str,
}

impl From<Fail> for Error {
  fn from(fail: Fail) -> Self {
    Error::Syntax { message: fail.message.to_owned(), at: fail.at as usize }
  }
}

/// Parses `text`, without a byte order mark, into `tree`, with the preprocessor symbols `symbols` defined. Fails
/// where Roslyn reports an error, but for `#error` directives.
pub(crate) fn parse(text: &str, symbols: &[&str], tree: &mut Tree) -> Result<(), Error> {
  tree.clear();
  tree.text.push_str(text);
  let mut lexer = lexer::Lexer::new(text, symbols, &mut tree.trivia);
  lexer.run()?;
  let tokens = std::mem::take(&mut lexer.tokens);
  let structures = std::mem::take(&mut lexer.dirs.tree);
  let placed = std::mem::take(&mut lexer.dirs.placed);
  drop(lexer);
  let mut parser = parser::Parser::new(&tokens, tree);
  let root = parser.parse_compilation_unit();
  if let Some(fatal) = parser.fatal {
    return Err(fatal.into());
  }
  let root = root?;
  tree.root = root.as_node().unwrap_or(NONE);
  place_structures(tree, &structures, &placed);
  Ok(())
}

/// Appends the directives' structures, built in a tree of their own, after the text's tokens, and points their
/// trivia at them.
fn place_structures(tree: &mut Tree, structures: &Tree, placed: &[(u32, u32)]) {
  if placed.is_empty() {
    return;
  }
  let (nodes, slots, tokens, trivia) = (
    tree.nodes.len() as u32,
    tree.slots.len() as u32,
    tree.tokens.len() as u32,
    tree.trivia.len() as u32,
  );
  tree.slots.extend(structures.slots.iter().map(|elem| {
    if let Some(node) = elem.as_node() {
      Elem::node(node + nodes)
    } else if let Some(token) = elem.as_token() {
      Elem::token(token + tokens)
    } else {
      *elem
    }
  }));
  tree.trivia.extend_from_slice(&structures.trivia);
  tree.tokens.extend(structures.tokens.iter().map(|token| {
    let mut token = *token;
    token.leading += trivia;
    token.trailing += trivia;
    token.end += trivia;
    if token.parent != NONE {
      token.parent += nodes;
    }
    token
  }));
  tree.nodes.extend(structures.nodes.iter().map(|node| {
    let mut node = *node;
    node.first_slot += slots;
    node.first_token += tokens;
    node.end_token += tokens;
    if node.parent != NONE {
      node.parent += nodes;
    }
    node
  }));
  for &(at, node) in placed {
    tree.trivia[at as usize].structure = node + nodes;
  }
}

#[cfg(test)]
mod tests {
  use super::lexer::{Lexed, Lexer};
  use super::*;
  use crate::csharp::syntax::SyntaxKind;
  use crate::csharp::syntax::TriviaData;

  fn show(
    text: &str,
    trivia: &[TriviaData],
    range: std::ops::Range<u32>,
    mark: char,
    out: &mut String,
  ) {
    for at in range {
      let it = trivia[at as usize];
      let content = &text[it.start as usize..(it.start + it.len) as usize];
      out.push_str(&format!(" {mark}{}:{content:?}", it.kind.name()));
    }
  }

  /// The tokens of the text as the parser adds them, with their trivia.
  fn flatten(text: &str, trivia: &[TriviaData], tokens: &[Lexed]) -> Vec<String> {
    fn walk(
      tokens: &[Lexed],
      at: usize,
      text: &str,
      trivia: &[TriviaData],
      out: &mut Vec<String>,
      pending: &mut Option<std::ops::Range<u32>>,
    ) {
      let token = tokens[at];
      if token.kind == SyntaxKind::InterpolatedStringToken {
        let mut part = token.parts as usize;
        loop {
          let kind = tokens[part].kind;
          walk(tokens, part, text, trivia, out, pending);
          part += 1;
          if matches!(
            kind,
            SyntaxKind::InterpolatedStringEndToken | SyntaxKind::InterpolatedRawStringEndToken
          ) {
            return;
          }
        }
      }
      if token.kind == SyntaxKind::EndOfFileToken && token.parts == u32::MAX {
        *pending = Some(token.leading..token.trailing);
        return;
      }
      let mut line = format!(
        "{} {:?}",
        token.kind.name(),
        &text[token.start as usize..(token.start + token.len) as usize]
      );
      let leading = pending.take().unwrap_or(token.leading..token.trailing);
      show(text, trivia, leading, '<', &mut line);
      show(text, trivia, token.trailing..token.end, '>', &mut line);
      out.push(line);
    }
    let mut out = Vec::new();
    let mut pending = None;
    for at in 0.. {
      walk(tokens, at, text, trivia, &mut out, &mut pending);
      if tokens[at].kind == SyntaxKind::EndOfFileToken {
        break;
      }
    }
    out
  }

  /// Compares the lexer's tokens with the tokens of the trees that the oracle wrote to `TIDY_CSHARP_TREES`, for the
  /// sources in `TIDY_CSHARP_SOURCES`.
  #[test]
  #[ignore]
  fn lexes_as_roslyn() {
    let trees =
      std::path::PathBuf::from(std::env::var("TIDY_CSHARP_TREES").expect("TIDY_CSHARP_TREES"));
    let sources =
      std::path::PathBuf::from(std::env::var("TIDY_CSHARP_SOURCES").expect("TIDY_CSHARP_SOURCES"));
    let mut stack = vec![trees.clone()];
    let (mut passed, mut failed, mut rejected) = (0, 0, 0);
    while let Some(dir) = stack.pop() {
      for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
          stack.push(path);
          continue;
        }
        let relative = path.strip_prefix(&trees).unwrap().to_string_lossy().to_string();
        let (source, error) = if let Some(it) = relative.strip_suffix(".tree") {
          (it.to_owned(), false)
        } else if let Some(it) = relative.strip_suffix(".error") {
          (it.to_owned(), true)
        } else {
          continue;
        };
        let Ok(text) = std::fs::read_to_string(sources.join(&source)) else { continue };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned();
        let mut trivia = Vec::new();
        let mut lexer = Lexer::new(&text, &[], &mut trivia);
        let result = lexer.run();
        let tokens = std::mem::take(&mut lexer.tokens);
        drop(lexer);
        if error {
          rejected += result.is_err() as usize;
          continue;
        }
        if let Err(fail) = result {
          failed += 1;
          if failed < 10 {
            eprintln!(
              "{source}: {fail:?} {:?}",
              &text[fail.at as usize..(fail.at as usize + 40).min(text.len())]
            );
          }
          continue;
        }
        let tree = Tree::load(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let expected: Vec<String> = tree
          .root()
          .tokens()
          .map(|token| {
            let mut line = format!("{} {:?}", token.kind().name(), token.text());
            for it in token.leading_trivia().iter() {
              line.push_str(&format!(" <{}:{:?}", it.kind().name(), it.full_text()));
            }
            for it in token.trailing_trivia().iter() {
              line.push_str(&format!(" >{}:{:?}", it.kind().name(), it.full_text()));
            }
            line
          })
          .collect();
        let actual = flatten(&text, &trivia, &tokens);
        let (mut i, mut j) = (0, 0);
        let mut ok = true;
        while i < expected.len() && j < actual.len() {
          let (e, a) = (&expected[i], &actual[j]);
          if e.starts_with("Omitted") {
            i += 1;
            continue;
          }
          // The parser decides contextual keywords, `>>` and `..`.
          let e_rest = e.split_once(' ').map_or("", |it| it.1);
          let a_rest = a.split_once(' ').map_or("", |it| it.1);
          if e == a || e_rest == a_rest {
            i += 1;
            j += 1;
            continue;
          }
          let merged = ["GreaterThanGreaterThan", "DotDotToken"].iter().any(|it| e.starts_with(it));
          if merged {
            let parts = if e.starts_with("GreaterThanGreaterThanGreaterThanEquals") {
              3
            } else if e.starts_with("GreaterThanGreaterThanGreaterThan") {
              3
            } else {
              2
            };
            i += 1;
            j += parts;
            continue;
          }
          ok = false;
          if failed < 10 {
            eprintln!("{source}\n  expected {e}\n  actual   {a}");
          }
          break;
        }
        if ok {
          passed += 1;
        } else {
          failed += 1;
        }
      }
    }
    eprintln!("lexer: {passed} pass, {failed} fail, {rejected} rejected of the errors");
    assert_eq!(failed, 0);
  }
}
