//! CSharpier's printer: its `SyntaxPrinter`, from Roslyn's syntax nodes to docs. Each file ports the CSharpier file of
//! the same name, and each function the method of the same name.

mod argument_list_like_syntax;
mod argument_list_with_trailing_lambda;
mod attribute_lists;
mod constraint_clauses;
mod csharpier_ignore;
mod extra_new_lines;
mod members_with_forced_lines;
mod modifiers;
mod namespace_like_printer;
mod node;
mod optional_braces;
mod right_hand_side;
mod separated_syntax_list;
mod syntax_node_extensions;
mod syntax_node_printers;
mod token;
mod trailing_comma;
mod unhandled_node;
mod using_directives;

use super::doc::{self, Doc, Docs, GroupId, PrintOptions};
use super::syntax::{Tree, Trivia};
use crate::Error;
use bumpalo::Bump;
#[cfg(tidy_bench)]
use rustc_hash::FxHashMap;

/// Prints `tree` into `output`.
pub(crate) fn print(
  tree: &Tree,
  options: &PrintOptions<'_>,
  output: &mut String,
) -> Result<(), Error> {
  ARENA.with(|arena| {
    let mut bump = arena.take();
    bump.reset();
    let result = print_in(&bump, tree, options, output);
    // Keeps the arena for the next file, unless a huge file made it huge.
    if bump.allocated_bytes() <= ARENA_LIMIT {
      arena.set(bump);
    }
    result
  })
}

/// The largest arena that a thread keeps between files.
const ARENA_LIMIT: usize = 64 << 20;

thread_local! {
  static ARENA: std::cell::Cell<Bump> = std::cell::Cell::new(Bump::new());
}

fn print_in(
  bump: &Bump,
  tree: &Tree,
  options: &PrintOptions<'_>,
  output: &mut String,
) -> Result<(), Error> {
  let mut context = Context::new(Docs::new(bump), options.end_of_line, tree.text());
  let document = node::print(tree.root(), &mut context);
  if context.state.too_deep {
    return Err(Error::TooDeep);
  }
  // Texts come from the text and the printers, which are ASCII.
  doc::print(document, options, tree.text().is_ascii(), output);
  Ok(())
}
/// The doc of `tree`, as CSharpier's `DocSerializer` writes it for `IncludeDocTree`: after printing, which turns the
/// lines in `ForceFlat` into spaces.
#[cfg(tidy_bench)]
pub(crate) fn serialize(tree: &Tree) -> String {
  let bump = Bump::new();
  let text = tree.text();
  let line_ending = match text.find('\n') {
    Some(at) if text[..at].ends_with('\r') => "\r\n",
    _ => "\n",
  };
  let mut context = Context::new_with_names(Docs::new(&bump), line_ending, text);
  let document = node::print(tree.root(), &mut context);
  doc::propagate_breaks(document);
  doc::serialize(document, context.group_names.as_deref().unwrap_or(&[]))
}

/// CSharpier's `CSharpPrintingContext`.
pub(crate) struct Context<'a> {
  pub d: Docs<'a>,
  /// `LineEnding`.
  pub line_ending: &'a str,
  pub state: State<'a>,
  /// Whether the text has `csharpier-ignore` comments: if not, nodes needn't be checked for them.
  pub ignores: bool,
  next_id: u32,
  #[cfg(tidy_bench)]
  group_numbers: FxHashMap<&'static str, u32>,
  #[cfg(tidy_bench)]
  next_group: u32,
  #[cfg(tidy_bench)]
  group_names: Option<Vec<&'a str>>,
}

/// `PrintingContextState`.
#[derive(Default)]
pub(crate) struct State<'a> {
  pub printing_depth: u32,
  /// Set where CSharpier throws `InTooDeepException`.
  pub too_deep: bool,
  pub next_trivia_needs_line: bool,
  pub in_interpolated_string: bool,
  /// `TrailingComma`: a trailing comment, and the comma to print before it.
  pub trailing_comma: Option<(Trivia<'a>, Doc<'a>)>,
}

impl<'a> Context<'a> {
  fn new(d: Docs<'a>, line_ending: &str, text: &str) -> Self {
    Context {
      d,
      line_ending: d.str(line_ending),
      state: State::default(),
      ignores: text.contains("csharpier-ignore"),
      next_id: 0,
      #[cfg(tidy_bench)]
      group_numbers: FxHashMap::default(),
      #[cfg(tidy_bench)]
      next_group: 0,
      #[cfg(tidy_bench)]
      group_names: None,
    }
  }

  #[cfg(tidy_bench)]
  fn new_with_names(d: Docs<'a>, line_ending: &str, text: &str) -> Self {
    let mut c = Self::new(d, line_ending, text);
    c.group_names = Some(Vec::new());
    c
  }

  /// `GroupFor`: `value` with a number, `"LambdaArguments #2"`.
  #[inline]
  pub fn group_for(&mut self, value: &'static str) -> GroupId {
    let id = self.next_id;
    self.next_id += 1;
    #[cfg(tidy_bench)]
    if let Some(names) = &mut self.group_names {
      let number = self.group_numbers.entry(value).or_default();
      *number += 1;
      let number = *number;
      let name = Self::numbered(self.d.bump, value, " #", number);
      names.push(name);
    }
    let _ = value;
    GroupId(id)
  }

  /// `prefix`, `infix` and `number`, in the arena.
  #[cfg(tidy_bench)]
  fn numbered(bump: &'a Bump, prefix: &str, infix: &str, number: u32) -> &'a str {
    let mut digits = [0u8; 10];
    let mut at = digits.len();
    let mut rest = number;
    loop {
      at -= 1;
      digits[at] = b'0' + (rest % 10) as u8;
      rest /= 10;
      if rest == 0 {
        break;
      }
    }
    let mut text =
      bumpalo::collections::String::with_capacity_in(prefix.len() + infix.len() + 10, bump);
    text.push_str(prefix);
    text.push_str(infix);
    text.extend(digits[at..].iter().map(|it| *it as char));
    text.into_bump_str()
  }

  /// `Doc.NextGroupId()`, after `prefix`.
  #[inline]
  pub fn next_group_id(&mut self, prefix: &str) -> GroupId {
    let id = self.next_id;
    self.next_id += 1;
    #[cfg(tidy_bench)]
    if let Some(names) = &mut self.group_names {
      self.next_group += 1;
      let name = Self::numbered(self.d.bump, prefix, "Group_", self.next_group);
      names.push(name);
    }
    let _ = prefix;
    GroupId(id)
  }
}

/// What the printers use.
mod prelude {
  pub(super) use super::super::doc::{
    Doc, GroupId, contains_break, dotnet_trim, remove_initial_double_hard_line,
    remove_initial_double_hard_line_list,
  };
  pub(super) use super::super::syntax::{
    Node, SeparatedList, SyntaxKind, SyntaxList, Token, TokenList, Trivia, TriviaList, Typed,
    nodes, nodes::*,
  };
  pub(super) use super::syntax_node_printers::*;
  pub(super) use super::{
    Context, argument_list_like_syntax, argument_list_with_trailing_lambda, attribute_lists,
    constraint_clauses, csharpier_ignore, extra_new_lines, members_with_forced_lines, modifiers,
    namespace_like_printer, node, optional_braces, right_hand_side, separated_syntax_list, token,
    trailing_comma, unhandled_node, using_directives,
  };
  pub(super) use bumpalo::collections::Vec as BumpVec;
  pub(super) use smallvec::SmallVec;
}
