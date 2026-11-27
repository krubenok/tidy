//! CSharpier's docs (`DocTypes`) and its printer (`DocPrinter`, `DocFitter` and `PropagateBreaks`), ported as they are:
//! CSharpier's printer differs from Prettier's, with comments, directives, regions and trimming of its own.
//!
//! Docs live in a bump arena. As in CSharpier, the printers change some docs after they make them: the contents of a
//! concat, an indent or a group, and whether a group breaks.

use bumpalo::Bump;
use bumpalo::collections::Vec as BumpVec;
use rustc_hash::FxHashMap;
use std::cell::{Cell, RefCell};

/// A line, CSharpier's `LineDoc` and its kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names, reason = "CSharpier's names")]
pub enum Line {
  /// `Doc.Line`: a space when flat.
  Line,
  /// `Doc.SoftLine`: nothing when flat.
  Soft,
  /// `Doc.HardLine`.
  Hard,
  /// `Doc.HardLineNoTrim`: keeps the whitespace before it.
  HardNoTrim,
  /// `Doc.HardLineForTrivia`.
  HardForTrivia,
  /// `Doc.HardLineIfNoPreviousLine`: nothing right after a line break.
  HardIfNoPreviousLine,
  /// `Doc.HardLineIfNoPreviousLineForTrivia`.
  HardIfNoPreviousLineForTrivia,
  /// `Doc.LiteralLine`: a line break without an indent.
  Literal,
}

impl Line {
  /// Whether it is a `HardLine` or a `LiteralLine`: CSharpier's `LineType.Hard`.
  pub fn is_hard(self) -> bool {
    !matches!(self, Line::Line | Line::Soft)
  }

  /// Whether it is a `HardLine` (not a `LiteralLine`).
  pub fn is_hard_line(self) -> bool {
    self.is_hard() && self != Line::Literal
  }

  fn is_for_trivia(self) -> bool {
    matches!(self, Line::HardForTrivia | Line::HardIfNoPreviousLineForTrivia)
  }

  fn squash(self) -> bool {
    matches!(self, Line::HardIfNoPreviousLine | Line::HardIfNoPreviousLineForTrivia)
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentType {
  SingleLine,
  MultiLine,
}

/// A doc. It is cheap to copy; containers point into the arena.
#[derive(Clone, Copy, Debug, Default)]
pub enum Doc<'a> {
  /// `Doc.Null`.
  #[default]
  Null,
  /// `StringDoc`.
  Text(&'a str),
  /// `Doc.Directive`: a `StringDoc` that doesn't count when measuring.
  Directive(&'a str),
  Line(Line),
  BreakParent,
  Trim,
  Concat(&'a Concat<'a>),
  Group(&'a Group<'a>),
  Indent(&'a Cell<Doc<'a>>),
  IfBreak(&'a IfBreak<'a>),
  ForceFlat(&'a Cell<Doc<'a>>),
  AlwaysFits(&'a Cell<Doc<'a>>),
  LeadingComment(&'a str, CommentType),
  TrailingComment(&'a str, CommentType),
  /// `Doc.BeginRegion`, or `Doc.EndRegion` if `true`.
  Region(&'a str, bool),
}

impl PartialEq for Doc<'_> {
  /// The identity of docs, as CSharpier compares them: equal leaves, or the same container.
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Doc::Null, Doc::Null) | (Doc::BreakParent, Doc::BreakParent) | (Doc::Trim, Doc::Trim) => {
        true
      }
      (Doc::Text(a), Doc::Text(b)) | (Doc::Directive(a), Doc::Directive(b)) => a == b,
      (Doc::Line(a), Doc::Line(b)) => a == b,
      (Doc::Concat(a), Doc::Concat(b)) => std::ptr::eq(*a, *b),
      (Doc::Group(a), Doc::Group(b)) => std::ptr::eq(*a, *b),
      (Doc::Indent(a), Doc::Indent(b))
      | (Doc::ForceFlat(a), Doc::ForceFlat(b))
      | (Doc::AlwaysFits(a), Doc::AlwaysFits(b)) => std::ptr::eq(*a, *b),
      (Doc::IfBreak(a), Doc::IfBreak(b)) => std::ptr::eq(*a, *b),
      (Doc::LeadingComment(a, x), Doc::LeadingComment(b, y))
      | (Doc::TrailingComment(a, x), Doc::TrailingComment(b, y)) => a == b && x == y,
      (Doc::Region(a, x), Doc::Region(b, y)) => a == b && x == y,
      _ => false,
    }
  }
}

impl<'a> Doc<'a> {
  pub const LINE: Doc<'a> = Doc::Line(Line::Line);
  pub const SOFT_LINE: Doc<'a> = Doc::Line(Line::Soft);
  pub const HARD_LINE: Doc<'a> = Doc::Line(Line::Hard);
  pub const HARD_LINE_NO_TRIM: Doc<'a> = Doc::Line(Line::HardNoTrim);
  pub const HARD_LINE_FOR_TRIVIA: Doc<'a> = Doc::Line(Line::HardForTrivia);
  pub const HARD_LINE_IF_NO_PREVIOUS_LINE: Doc<'a> = Doc::Line(Line::HardIfNoPreviousLine);
  pub const HARD_LINE_IF_NO_PREVIOUS_LINE_FOR_TRIVIA: Doc<'a> =
    Doc::Line(Line::HardIfNoPreviousLineForTrivia);
  pub const LITERAL_LINE: Doc<'a> = Doc::Line(Line::Literal);

  pub fn is_null(self) -> bool {
    matches!(self, Doc::Null)
  }

  /// `is HardLine`.
  pub fn is_hard_line(self) -> bool {
    matches!(self, Doc::Line(line) if line.is_hard_line())
  }

  /// `is LineDoc`, for any line.
  pub fn is_line(self) -> bool {
    matches!(self, Doc::Line(_))
  }

  /// The items of a concat, or `None`.
  pub fn concat_items(self) -> Option<&'a Concat<'a>> {
    match self {
      Doc::Concat(concat) => Some(concat),
      _ => None,
    }
  }
}

/// `Concat`: docs next to each other. Its items can change after it is made, as in CSharpier.
pub struct Concat<'a> {
  pub items: RefCell<BumpVec<'a, Doc<'a>>>,
}

impl std::fmt::Debug for Concat<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_list().entries(self.items.borrow().iter()).finish()
  }
}

impl<'a> Concat<'a> {
  pub fn len(&self) -> usize {
    self.items.borrow().len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.borrow().is_empty()
  }

  pub fn get(&self, index: usize) -> Doc<'a> {
    self.items.borrow()[index]
  }

  pub fn last(&self) -> Option<Doc<'a>> {
    self.items.borrow().last().copied()
  }

  pub fn remove(&self, index: usize) -> Doc<'a> {
    self.items.borrow_mut().remove(index)
  }
}

/// `Group`, or a `ConditionalGroup` if it has options.
pub struct Group<'a> {
  pub contents: Cell<Doc<'a>>,
  pub broken: Cell<bool>,
  /// Whether `propagate_breaks` has been through it: CSharpier's `alreadyVisitedSet`.
  pub visited: Cell<bool>,
  pub id: Option<&'a str>,
  /// A conditional group's options; its contents are the first.
  pub options: Option<&'a [Doc<'a>]>,
}

impl std::fmt::Debug for Group<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Group")
      .field("id", &self.id)
      .field("broken", &self.broken.get())
      .field("contents", &self.contents.get())
      .finish()
  }
}

/// `IfBreak`, or `IndentIfBreak`, whose break contents are its flat contents indented.
#[derive(Debug)]
pub struct IfBreak<'a> {
  pub break_contents: Doc<'a>,
  pub flat_contents: Doc<'a>,
  pub id: Option<&'a str>,
  #[cfg_attr(not(tidy_bench), allow(dead_code, reason = "for the serializer"))]
  pub indent_if_break: bool,
}

/// Makes docs in an arena: CSharpier's `Doc.*` helpers.
#[derive(Clone, Copy)]
pub struct Docs<'a> {
  pub bump: &'a Bump,
}

impl<'a> Docs<'a> {
  pub fn new(bump: &'a Bump) -> Self {
    Docs { bump }
  }

  /// A copy of `text` in the arena.
  pub fn str(self, text: &str) -> &'a str {
    self.bump.alloc_str(text)
  }

  /// `Doc.Concat`: nothing is `Doc.Null`, and one doc is itself.
  pub fn concat(self, docs: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let docs = docs.into_iter();
    let mut items = BumpVec::with_capacity_in(docs.size_hint().0, self.bump);
    for doc in docs {
      items.push(doc);
    }
    self.concat_vec(items)
  }

  /// An empty list of docs in the arena, for [`Docs::concat_vec`].
  pub fn vec(self, capacity: usize) -> BumpVec<'a, Doc<'a>> {
    BumpVec::with_capacity_in(capacity, self.bump)
  }

  /// `Doc.Concat` of a list, without copying it.
  pub fn concat_vec(self, items: BumpVec<'a, Doc<'a>>) -> Doc<'a> {
    match items.len() {
      0 => Doc::Null,
      1 => items[0],
      _ => Doc::Concat(self.bump.alloc(Concat { items: RefCell::new(items) })),
    }
  }

  /// `Doc.Group` of a list.
  pub fn group_vec(self, items: BumpVec<'a, Doc<'a>>) -> Doc<'a> {
    let contents = self.concat_vec(items);
    self.group(contents)
  }

  /// `Doc.Indent` of a list.
  pub fn indent_vec(self, items: BumpVec<'a, Doc<'a>>) -> Doc<'a> {
    let contents = self.concat_vec(items);
    self.indent(contents)
  }

  /// `Doc.GroupWithId` of a concat.
  pub fn group_with_id_of(self, id: &'a str, docs: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let contents = self.concat(docs);
    self.group_with_id(Some(id), contents)
  }

  /// `Doc.Group`.
  pub fn group(self, contents: Doc<'a>) -> Doc<'a> {
    self.group_with_id(None, contents)
  }

  /// `Doc.Group` of a concat.
  pub fn group_of(self, docs: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let contents = self.concat(docs);
    self.group(contents)
  }

  /// `Doc.GroupWithId`.
  pub fn group_with_id(self, id: Option<&'a str>, contents: Doc<'a>) -> Doc<'a> {
    Doc::Group(self.bump.alloc(Group {
      contents: Cell::new(contents),
      broken: Cell::new(false),
      visited: Cell::new(false),
      id,
      options: None,
    }))
  }

  /// `Doc.ConditionalGroup`.
  pub fn conditional_group(self, options: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let mut list = BumpVec::new_in(self.bump);
    list.extend(options);
    assert!(!list.is_empty(), "Options was an empty array");
    let options = list.into_bump_slice();
    Doc::Group(self.bump.alloc(Group {
      contents: Cell::new(options[0]),
      broken: Cell::new(false),
      visited: Cell::new(false),
      id: None,
      options: Some(options),
    }))
  }

  /// `Doc.Indent`.
  pub fn indent(self, contents: Doc<'a>) -> Doc<'a> {
    Doc::Indent(self.bump.alloc(Cell::new(contents)))
  }

  /// `Doc.Indent` of a concat.
  pub fn indent_of(self, docs: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let contents = self.concat(docs);
    self.indent(contents)
  }

  /// `Doc.IndentIf`.
  pub fn indent_if(self, condition: bool, contents: Doc<'a>) -> Doc<'a> {
    if condition { self.indent(contents) } else { contents }
  }

  /// `Doc.IfBreak(breakContents, flatContents, groupId)`.
  pub fn if_break(
    self,
    break_contents: Doc<'a>,
    flat_contents: Doc<'a>,
    id: Option<&'a str>,
  ) -> Doc<'a> {
    Doc::IfBreak(self.bump.alloc(IfBreak {
      break_contents,
      flat_contents,
      id,
      indent_if_break: false,
    }))
  }

  /// `Doc.IndentIfBreak`.
  pub fn indent_if_break(self, contents: Doc<'a>, id: &'a str) -> Doc<'a> {
    let break_contents = self.indent(contents);
    Doc::IfBreak(self.bump.alloc(IfBreak {
      break_contents,
      flat_contents: contents,
      id: Some(id),
      indent_if_break: true,
    }))
  }

  /// `Doc.ForceFlat`.
  pub fn force_flat(self, docs: impl IntoIterator<Item = Doc<'a>>) -> Doc<'a> {
    let contents = self.concat(docs);
    Doc::ForceFlat(self.bump.alloc(Cell::new(contents)))
  }

  /// `Doc.AlwaysFits`.
  pub fn always_fits(self, contents: Doc<'a>) -> Doc<'a> {
    Doc::AlwaysFits(self.bump.alloc(Cell::new(contents)))
  }

  pub fn begin_region(self, text: &'a str) -> Doc<'a> {
    Doc::Region(text, false)
  }

  pub fn end_region(self, text: &'a str) -> Doc<'a> {
    Doc::Region(text, true)
  }
}

// ───────────────────────────── utilities ─────────────────────────────

/// `DocUtilities.ContainsBreak`.
pub fn contains_break(doc: Doc<'_>) -> bool {
  match doc {
    Doc::Group(group) if group.broken.get() => true,
    Doc::Line(line) if line.is_hard() => true,
    Doc::BreakParent => true,
    Doc::Group(group) => contains_break(group.contents.get()),
    Doc::Indent(contents) | Doc::ForceFlat(contents) => contents_break(contents.get()),
    Doc::Concat(concat) => concat.items.borrow().iter().any(|it| contains_break(*it)),
    Doc::IfBreak(if_break) => contains_break(if_break.flat_contents),
    _ => false,
  }
}

fn contents_break(doc: Doc<'_>) -> bool {
  contains_break(doc)
}

/// `DocUtilities.RemoveInitialDoubleHardLine` of a list of docs.
pub fn remove_initial_double_hard_line_list<'a>(docs: &mut [Doc<'a>]) {
  let mut remove_next = false;
  remove_in_list(docs, &mut remove_next);
}

fn remove_in_list<'a>(docs: &mut [Doc<'a>], remove_next: &mut bool) {
  for doc in docs.iter_mut() {
    if doc.is_hard_line() {
      if *remove_next {
        *doc = Doc::Null;
        return;
      }
      *remove_next = true;
    } else {
      remove_in_doc(*doc, remove_next);
      return;
    }
  }
}

/// `DocUtilities.RemoveInitialDoubleHardLine` of a doc.
pub fn remove_initial_double_hard_line(doc: Doc<'_>) -> Doc<'_> {
  let mut remove_next = false;
  remove_in_doc(doc, &mut remove_next);
  doc
}

fn remove_in_doc(doc: Doc<'_>, remove_next: &mut bool) {
  match doc {
    Doc::Indent(contents) => {
      if contents.get().is_hard_line() {
        if *remove_next {
          contents.set(Doc::Null);
          return;
        }
        *remove_next = true;
      } else {
        remove_in_doc(contents.get(), remove_next);
      }
    }
    Doc::Group(group) => {
      if group.contents.get().is_hard_line() {
        if *remove_next {
          group.contents.set(Doc::Null);
          return;
        }
        *remove_next = true;
      } else {
        remove_in_doc(group.contents.get(), remove_next);
      }
    }
    Doc::Concat(concat) => {
      let mut items = concat.items.borrow_mut();
      remove_in_list(&mut items, remove_next);
    }
    _ => {}
  }
}

// ───────────────────────────── widths ─────────────────────────────

/// CSharpier's `GetPrintedWidth`: two for wide characters of East Asian scripts, one for each UTF-16 unit otherwise.
pub fn width(text: &str) -> usize {
  if text.is_ascii() {
    return text.len();
  }
  text.chars().map(char_width).sum()
}

fn char_width(char: char) -> usize {
  let c = char as u32;
  if c > 0xFFFF {
    // A surrogate pair: two units of width one.
    return 2;
  }
  let wide = c >= 0x1100
    && (c <= 0x115f
      || c == 0x2329
      || c == 0x232a
      || ((0x2e80..=0xa4cf).contains(&c) && c != 0x303f)
      || (0xac00..=0xd7a3).contains(&c)
      || (0xf900..=0xfaff).contains(&c)
      || (0xfe10..=0xfe19).contains(&c)
      || (0xfe30..=0xfe6f).contains(&c)
      || (0xff00..=0xff60).contains(&c)
      || (0xffe0..=0xffe6).contains(&c));
  if wide { 2 } else { 1 }
}

/// CSharpier's `CalculateCurrentLeadingIndentation`: a tab counts as an indent.
pub fn leading_indentation(line: &str, indent_size: usize) -> usize {
  let mut result = 0;
  for char in line.chars() {
    match char {
      ' ' => result += 1,
      '\t' => result += indent_size,
      _ => break,
    }
  }
  result
}

/// .NET's `StringReader.ReadLine`, over a whole text: lines split at `\r\n`, `\r` or `\n`.
pub fn read_lines(text: &str) -> impl Iterator<Item = &str> {
  let mut rest = Some(text);
  std::iter::from_fn(move || {
    let text = rest?;
    if text.is_empty() {
      rest = None;
      return None;
    }
    match text.find(['\r', '\n']) {
      Some(at) => {
        let skip = if text[at..].starts_with("\r\n") { 2 } else { 1 };
        rest = Some(&text[at + skip..]);
        Some(&text[..at])
      }
      None => {
        rest = None;
        Some(text)
      }
    }
  })
}

/// .NET's `string.Trim()`: Unicode whitespace at both ends.
pub fn dotnet_trim(text: &str) -> &str {
  text.trim_matches(is_dotnet_whitespace)
}

/// .NET's `char.IsWhiteSpace`.
pub fn is_dotnet_whitespace(char: char) -> bool {
  matches!(char, '\t'..='\r' | ' ' | '\u{85}' | '\u{a0}')
    || (char as u32 > 0xff && char.is_whitespace())
}

// ───────────────────────────── PropagateBreaks ─────────────────────────────

/// `PropagateBreaks.RunOn`: breaks the groups around hard lines, and turns the lines inside `ForceFlat` into spaces.
#[cfg(tidy_bench)]
pub fn propagate_breaks(document: Doc<'_>) {
  propagate_breaks_with(document, &mut Vec::new(), &mut Vec::new());
}

enum Item<'a> {
  Doc(Doc<'a>),
  /// Exits the doc under it.
  Exit,
}

fn propagate_breaks_with<'a>(
  document: Doc<'a>,
  stack: &mut Vec<Item<'a>>,
  groups: &mut Vec<&'a Group<'a>>,
) {
  let mut force_flat = 0;
  let mut can_skip_break = false;
  let mut string_count = 0usize;
  let mut string_count_at_last_hard_line = 0usize;

  fn break_parent(groups: &[&Group<'_>]) {
    if let Some(parent) = groups.last()
      && parent.options.is_none()
    {
      parent.broken.set(true);
    }
  }

  stack.push(Item::Doc(document));
  while let Some(top) = stack.last() {
    let doc = match top {
      Item::Exit => {
        stack.pop();
        let Some(Item::Doc(doc)) = stack.pop() else { unreachable!() };
        on_exit(doc, &mut force_flat, &mut can_skip_break, groups, break_parent);
        continue;
      }
      Item::Doc(doc) => *doc,
    };

    // OnEnter
    let enter = match doc {
      Doc::Text(text) => {
        can_skip_break = false;
        if !text.is_empty() {
          string_count += 1;
        }
        true
      }
      Doc::Group(group) => {
        can_skip_break = true;
        groups.push(group);
        !group.visited.replace(true)
      }
      Doc::Line(line) if line.is_hard() => {
        if force_flat == 0 || line == Line::Literal {
          let at_start = string_count == string_count_at_last_hard_line;
          if line.is_for_trivia() && (at_start || can_skip_break) {
            if !at_start && groups.len() > 1 {
              let next = groups.pop().unwrap();
              groups.last().unwrap().broken.set(true);
              groups.push(next);
            }
          } else {
            break_parent(groups);
          }
          if line.is_hard_line() {
            string_count_at_last_hard_line = string_count;
          }
        }
        true
      }
      Doc::BreakParent => {
        if force_flat == 0 {
          break_parent(groups);
        }
        true
      }
      Doc::ForceFlat(_) => {
        force_flat += 1;
        true
      }
      _ => true,
    };

    if !enter {
      stack.pop();
      on_exit(doc, &mut force_flat, &mut can_skip_break, groups, break_parent);
      continue;
    }

    if matches!(doc, Doc::ForceFlat(_) | Doc::Group(_)) {
      stack.push(Item::Exit);
    } else {
      stack.pop();
    }

    match doc {
      Doc::Concat(concat) => {
        let mut items = concat.items.borrow_mut();
        for at in (0..items.len()).rev() {
          if force_flat > 0
            && let Doc::Line(line) = items[at]
            && line != Line::Literal
          {
            items[at] = Doc::Text(if line == Line::Soft { "" } else { " " });
          }
          if !items[at].is_null() {
            stack.push(Item::Doc(items[at]));
          }
        }
      }
      Doc::IfBreak(if_break) => {
        stack.push(Item::Doc(if_break.flat_contents));
        stack.push(Item::Doc(if_break.break_contents));
      }
      Doc::Group(group) => match group.options {
        Some(options) => {
          for option in options {
            stack.push(Item::Doc(*option));
          }
        }
        None => stack.push(Item::Doc(group.contents.get())),
      },
      Doc::Indent(contents) | Doc::ForceFlat(contents) => stack.push(Item::Doc(contents.get())),
      _ => {}
    }
  }

  fn on_exit<'a>(
    doc: Doc<'a>,
    force_flat: &mut usize,
    can_skip_break: &mut bool,
    groups: &mut Vec<&'a Group<'a>>,
    break_parent: fn(&[&Group<'_>]),
  ) {
    match doc {
      Doc::ForceFlat(_) => *force_flat -= 1,
      Doc::Group(_) => {
        *can_skip_break = false;
        let group = groups.pop().unwrap();
        if group.broken.get() {
          break_parent(groups);
        }
      }
      _ => {}
    }
  }
}

// ───────────────────────────── DocPrinter ─────────────────────────────

/// The options of the printer: CSharpier's `PrinterOptions`.
#[derive(Clone, Debug)]
pub struct PrintOptions<'e> {
  pub width: usize,
  pub indent_size: usize,
  pub use_tabs: bool,
  pub end_of_line: &'e str,
  pub trim_initial_lines: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
  Flat,
  Break,
  ForceFlat,
}

#[derive(Clone, Copy)]
struct Command<'a> {
  indent: u32,
  mode: Mode,
  doc: Doc<'a>,
}

struct Indent {
  value: String,
  length: usize,
  increased: Cell<u32>,
}

/// `Indenter`: indents in an arena, each made once.
struct Indents {
  list: Vec<Indent>,
  use_tabs: bool,
  size: usize,
}

impl Indents {
  fn new(use_tabs: bool, size: usize) -> Self {
    Indents {
      list: vec![Indent { value: String::new(), length: 0, increased: Cell::new(u32::MAX) }],
      use_tabs,
      size,
    }
  }

  fn increase(&mut self, at: u32) -> u32 {
    let increased = self.list[at as usize].increased.get();
    if increased != u32::MAX {
      return increased;
    }
    let indent = &self.list[at as usize];
    let mut value = indent.value.clone();
    if self.use_tabs {
      value.push('\t');
    } else {
      value.extend(std::iter::repeat_n(' ', self.size));
    }
    let length = indent.length + self.size;
    self.list.push(Indent { value, length, increased: Cell::new(u32::MAX) });
    let new = self.list.len() as u32 - 1;
    self.list[at as usize].increased.set(new);
    new
  }
}

/// The buffers of the printer, kept between files.
#[derive(Default)]
struct Buffers {
  propagate: Vec<Item<'static>>,
  groups: Vec<&'static Group<'static>>,
  remaining: Vec<Command<'static>>,
  scratch: Vec<Command<'static>>,
  group_modes: FxHashMap<usize, Mode>,
  indents: Option<Indents>,
  region_indents: Vec<u32>,
}

thread_local! {
  static BUFFERS: Cell<Buffers> = Cell::new(Buffers::default());
}

/// An empty list with the allocation of `list`, for items of another lifetime.
fn recycle<T, U>(mut list: Vec<T>) -> Vec<U> {
  list.clear();
  list.into_iter().map(|_| unreachable!()).collect()
}

/// `DocPrinter.Print`: propagates breaks, then prints `document`.
pub fn print(document: Doc<'_>, options: &PrintOptions<'_>, output: &mut String) {
  let mut buffers = BUFFERS.take();
  let mut stack = recycle(buffers.propagate);
  let mut groups = recycle(buffers.groups);
  propagate_breaks_with(document, &mut stack, &mut groups);
  buffers.propagate = recycle(stack);
  buffers.groups = recycle(groups);
  let indents = match buffers.indents.take() {
    Some(indents)
      if indents.use_tabs == options.use_tabs && indents.size == options.indent_size =>
    {
      indents
    }
    _ => Indents::new(options.use_tabs, options.indent_size),
  };
  let mut remaining = recycle(buffers.remaining);
  remaining.push(Command { indent: 0, mode: Mode::Break, doc: document });
  buffers.group_modes.clear();
  buffers.region_indents.clear();
  let mut printer = Printer {
    remaining,
    group_modes: std::mem::take(&mut buffers.group_modes),
    current_width: 0,
    output,
    should_remeasure: false,
    new_line_next_string_value: false,
    skip_next_new_line: false,
    options,
    indents,
    region_indents: std::mem::take(&mut buffers.region_indents),
    scratch: recycle(buffers.scratch),
  };
  while let Some(command) = printer.remaining.pop() {
    printer.process(command);
  }
  buffers.remaining = recycle(printer.remaining);
  buffers.scratch = recycle(printer.scratch);
  buffers.group_modes = printer.group_modes;
  buffers.region_indents = printer.region_indents;
  buffers.indents = Some(printer.indents);
  BUFFERS.set(buffers);
  let output = printer.output;
  let end = output.trim_end_matches(['\r', '\n']).len();
  output.truncate(end);
  output.push_str(options.end_of_line);
  if options.trim_initial_lines {
    let start = output.len() - output.trim_start_matches(['\n', '\r']).len();
    output.drain(..start);
  }
}

struct Printer<'a, 'o, 'e> {
  remaining: Vec<Command<'a>>,
  group_modes: FxHashMap<usize, Mode>,
  current_width: isize,
  output: &'o mut String,
  should_remeasure: bool,
  new_line_next_string_value: bool,
  skip_next_new_line: bool,
  options: &'o PrintOptions<'e>,
  indents: Indents,
  region_indents: Vec<u32>,
  scratch: Vec<Command<'a>>,
}

/// `TrimTrailingWhitespace`: the number of spaces and tabs it took off the end.
fn trim_trailing_whitespace(output: &mut String) -> usize {
  let end = output.trim_end_matches([' ', '\t']).len();
  let trimmed = output.len() - end;
  output.truncate(end);
  trimmed
}

fn ends_with_new_line_and_whitespace(output: &str) -> bool {
  output.trim_end_matches([' ', '\t']).ends_with('\n')
}

impl<'a> Printer<'a, '_, '_> {
  fn push(&mut self, doc: Doc<'a>, mode: Mode, indent: u32) {
    self.remaining.push(Command { indent, mode, doc });
  }

  fn indent_value(&self, indent: u32) -> &str {
    &self.indents.list[indent as usize].value
  }

  fn indent_length(&self, indent: u32) -> usize {
    self.indents.list[indent as usize].length
  }

  fn process(&mut self, command: Command<'a>) {
    let Command { indent, mode, doc } = command;
    match doc {
      Doc::Null => {}
      Doc::Text(text) | Doc::Directive(text) => self.process_string(text, indent),
      Doc::Concat(concat) => {
        let items = concat.items.borrow();
        // Nothing prints for `Doc.Null` and empty strings.
        for doc in items.iter().rev() {
          if !matches!(doc, Doc::Null | Doc::Text("")) {
            self.push(*doc, mode, indent);
          }
        }
      }
      Doc::Line(line) => self.process_line(line, mode, indent),
      Doc::Group(group) => self.process_group(group, mode, indent),
      Doc::Indent(contents) => {
        let indent = self.indents.increase(indent);
        self.push(contents.get(), mode, indent);
      }
      Doc::Trim => {
        self.current_width -= trim_trailing_whitespace(self.output) as isize;
        self.new_line_next_string_value = false;
      }
      Doc::IfBreak(if_break) => {
        // CSharpier throws when an `IfBreak` comes before the group it targets; this can't.
        let group_mode = match if_break.id {
          Some(id) => self.group_modes.get(&(id.as_ptr() as usize)).copied().unwrap_or(mode),
          None => mode,
        };
        let contents =
          if group_mode == Mode::Break { if_break.break_contents } else { if_break.flat_contents };
        self.push(contents, mode, indent);
      }
      Doc::BreakParent => {}
      Doc::LeadingComment(comment, kind) => {
        trim_trailing_whitespace(self.output);
        if (!self.output.is_empty() && !self.output.ends_with('\n'))
          || self.new_line_next_string_value
        {
          self.output.push_str(self.options.end_of_line);
        }
        self.append_comment(comment, kind, indent);
        self.current_width = self.indent_length(indent) as isize;
        self.new_line_next_string_value = false;
        self.skip_next_new_line = false;
      }
      Doc::TrailingComment(comment, _) => {
        trim_trailing_whitespace(self.output);
        self.output.push(' ');
        self.output.push_str(comment);
        self.current_width = self.indent_length(indent) as isize;
        if mode != Mode::ForceFlat {
          self.new_line_next_string_value = true;
          self.skip_next_new_line = true;
        }
      }
      Doc::ForceFlat(contents) => self.push(contents.get(), Mode::ForceFlat, indent),
      Doc::Region(text, is_end) => {
        let at = if is_end { self.region_indents.pop().unwrap_or(indent) } else { indent };
        self.output.push_str(&self.indents.list[at as usize].value);
        if !is_end {
          self.region_indents.push(indent);
        }
        self.output.push_str(text);
      }
      Doc::AlwaysFits(contents) => self.push(contents.get(), mode, indent),
    }
  }

  fn append_comment(&mut self, comment: &str, kind: CommentType, indent: u32) {
    let size = self.options.indent_size;
    let mut lines = read_lines(comment).peekable();
    let mut shift: isize = 0;
    if kind == CommentType::MultiLine
      && let Some(first) = lines.peek()
    {
      let first = leading_indentation(first, size) as isize;
      let current = leading_indentation(self.indent_value(indent), size) as isize;
      shift = current - first;
    }
    while let Some(line) = lines.next() {
      if kind == CommentType::SingleLine {
        self.output.push_str(&self.indents.list[indent as usize].value);
      } else {
        let mut spaces = leading_indentation(line, size) as isize + shift;
        if self.options.use_tabs {
          let indent_length = leading_indentation(self.indent_value(indent), size) as isize;
          if spaces >= indent_length {
            self.output.push_str(&self.indents.list[indent as usize].value);
            spaces -= indent_length;
          }
          while spaces > 0 && spaces >= size as isize {
            self.output.push('\t');
            spaces -= size as isize;
          }
        }
        if spaces > 0 {
          self.output.extend(std::iter::repeat_n(' ', spaces as usize));
        }
      }
      self.output.push_str(dotnet_trim(line));
      if lines.peek().is_none() {
        return;
      }
      self.output.push_str(self.options.end_of_line);
    }
  }

  fn process_string(&mut self, text: &str, indent: u32) {
    if text.is_empty() {
      return;
    }
    if self.new_line_next_string_value && self.skip_next_new_line && text == " " {
      return;
    }
    if self.new_line_next_string_value {
      trim_trailing_whitespace(self.output);
      self.output.push_str(self.options.end_of_line);
      self.output.push_str(&self.indents.list[indent as usize].value);
      self.current_width = self.indent_length(indent) as isize;
      self.new_line_next_string_value = false;
    }
    self.output.push_str(text);
    self.current_width += width(text) as isize;
  }

  fn process_line(&mut self, line: Line, mode: Mode, indent: u32) {
    if matches!(mode, Mode::Flat | Mode::ForceFlat) {
      match line {
        Line::Soft => return,
        Line::Line => {
          self.output.push(' ');
          self.current_width += 1;
          return;
        }
        _ => self.should_remeasure = true,
      }
    }
    if line.squash() && !self.output.is_empty() && ends_with_new_line_and_whitespace(self.output) {
      return;
    }
    if line == Line::Literal {
      if !self.output.is_empty() {
        self.output.push_str(self.options.end_of_line);
        self.current_width = 0;
      }
    } else {
      if !self.skip_next_new_line || !self.new_line_next_string_value {
        if line != Line::HardNoTrim {
          trim_trailing_whitespace(self.output);
        }
        self.output.push_str(self.options.end_of_line);
        self.output.push_str(&self.indents.list[indent as usize].value);
        self.current_width = self.indent_length(indent) as isize;
      }
      if self.skip_next_new_line {
        self.skip_next_new_line = false;
      }
    }
  }

  fn process_group(&mut self, group: &'a Group<'a>, mode: Mode, indent: u32) {
    if matches!(mode, Mode::Flat | Mode::ForceFlat) && !self.should_remeasure {
      self.push(group.contents.get(), if group.broken.get() { Mode::Break } else { mode }, indent);
    } else {
      self.should_remeasure = false;
      let mut possible = Command { indent, mode: Mode::Flat, doc: group.contents.get() };
      if !group.broken.get() && self.fits(possible) {
        self.remaining.push(possible);
      } else if let Some(options) = group.options {
        if group.broken.get() {
          self.push(*options.last().unwrap(), Mode::Break, indent);
        } else {
          let mut found = false;
          for option in &options[1..] {
            possible = Command { indent, mode, doc: *option };
            if !self.fits(possible) {
              continue;
            }
            self.remaining.push(possible);
            found = true;
            break;
          }
          if !found {
            self.remaining.push(possible);
          }
        }
      } else {
        self.push(group.contents.get(), Mode::Break, indent);
      }
    }
    if let Some(id) = group.id {
      let mode = self.remaining.last().unwrap().mode;
      self.group_modes.insert(id.as_ptr() as usize, mode);
    }
  }

  /// `DocFitter.Fits`.
  fn fits(&mut self, next: Command<'a>) -> bool {
    let mut remaining_width = self.options.width as isize - self.current_width;
    let mut scratch = std::mem::take(&mut self.scratch);
    scratch.clear();
    let mut output_length: isize = 0;
    let mut trailing_whitespace: isize = 0;
    let mut return_false_if_more_strings_found = false;
    scratch.push(next);
    let mut x = 0;
    let result = loop {
      if !(x < self.remaining.len() || !scratch.is_empty()) {
        break remaining_width > 0;
      }
      if remaining_width < 0 {
        break false;
      }
      let Command { indent, mode, doc } = match scratch.pop() {
        Some(command) => command,
        None => {
          x += 1;
          self.remaining[self.remaining.len() - x]
        }
      };
      match doc {
        Doc::Null => {}
        Doc::Directive(_) => continue,
        Doc::Text(text) => {
          if return_false_if_more_strings_found {
            break false;
          }
          output_length += text.len() as isize;
          trailing_whitespace = trailing_whitespace_length(text, trailing_whitespace);
          remaining_width -= width(text) as isize;
        }
        Doc::Concat(concat) => {
          let items = concat.items.borrow();
          for doc in items.iter().rev() {
            if !doc.is_null() {
              scratch.push(Command { indent, mode, doc: *doc });
            }
          }
        }
        Doc::Line(line) => {
          if matches!(mode, Mode::Flat | Mode::ForceFlat) {
            if line.is_for_trivia() {
              return_false_if_more_strings_found = false;
            } else if line.is_hard() {
              break true;
            }
            if line != Line::Soft {
              output_length += 1;
              trailing_whitespace += 1;
              remaining_width -= 1;
            }
          } else {
            break true;
          }
        }
        Doc::Group(group) => {
          let group_mode = if group.broken.get() { Mode::Break } else { mode };
          let contents = match group.options {
            Some(options) if group_mode == Mode::Break => *options.last().unwrap(),
            _ => group.contents.get(),
          };
          scratch.push(Command { indent, mode: group_mode, doc: contents });
          if let Some(id) = group.id {
            self.group_modes.insert(id.as_ptr() as usize, group_mode);
          }
        }
        Doc::Indent(contents) => {
          let indent = self.indents.increase(indent);
          scratch.push(Command { indent, mode, doc: contents.get() });
        }
        Doc::IfBreak(if_break) => {
          let if_break_mode =
            match if_break.id.and_then(|id| self.group_modes.get(&(id.as_ptr() as usize))) {
              Some(mode) => *mode,
              None => mode,
            };
          let contents = if if_break_mode == Mode::Break {
            if_break.break_contents
          } else {
            if_break.flat_contents
          };
          scratch.push(Command { indent, mode, doc: contents });
        }
        Doc::Trim => {
          output_length -= trailing_whitespace;
          remaining_width += trailing_whitespace;
          trailing_whitespace = 0;
        }
        Doc::LeadingComment(..) | Doc::TrailingComment(..) => {
          if output_length > 0 && mode != Mode::ForceFlat {
            return_false_if_more_strings_found = true;
          }
        }
        Doc::Region(..) => break false,
        Doc::ForceFlat(contents) => {
          scratch.push(Command { indent, mode: Mode::ForceFlat, doc: contents.get() })
        }
        Doc::BreakParent | Doc::AlwaysFits(_) => {}
      }
    };
    self.scratch = scratch;
    result
  }
}

fn trailing_whitespace_length(value: &str, existing: isize) -> isize {
  let length = value.bytes().rev().take_while(|it| matches!(it, b' ' | b'\t')).count();
  if length == value.len() { existing + length as isize } else { length as isize }
}

// ───────────────────────────── DocSerializer ─────────────────────────────

/// `DocSerializer.Serialize`: the doc as CSharpier writes it, to compare with the oracle's `doc` command.
#[cfg(tidy_bench)]
pub fn serialize(doc: Doc<'_>) -> String {
  let mut out = String::new();
  serialize_into(doc, &mut out, 0, None);
  out
}

#[cfg(tidy_bench)]
fn serialize_into<'a>(doc: Doc<'a>, out: &mut String, indent: usize, parent: Option<Doc<'a>>) {
  let pad = |out: &mut String, by: usize| out.extend(std::iter::repeat_n(' ', by * 4));
  match doc {
    Doc::Null => {
      pad(out, indent);
      out.push_str("Doc.Null");
    }
    Doc::AlwaysFits(contents) => {
      pad(out, indent);
      out.push_str("Doc.AlwaysFits(\n");
      serialize_into(contents.get(), out, indent + 1, Some(doc));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::Trim => {
      pad(out, indent);
      out.push_str("Doc.Trim");
    }
    Doc::Text(text) | Doc::Directive(text) => {
      pad(out, indent);
      let directive = matches!(doc, Doc::Directive(_));
      if directive {
        out.push_str("Doc.Directive(");
      }
      out.push('"');
      out.push_str(&text.replace('"', "\\\""));
      out.push('"');
      if directive {
        out.push(')');
      }
    }
    Doc::Line(line) => {
      pad(out, indent);
      out.push_str(match line {
        Line::Hard | Line::HardNoTrim => "Doc.HardLine",
        Line::HardForTrivia => "Doc.HardLineForTrivia",
        Line::HardIfNoPreviousLine => "Doc.HardLineIfNoPreviousLine",
        Line::HardIfNoPreviousLineForTrivia => "Doc.HardLineIfNoPreviousLineForTrivia",
        Line::Literal => "Doc.LiteralLine",
        Line::Line => "Doc.Line",
        Line::Soft => "Doc.SoftLine",
      });
    }
    Doc::BreakParent => {
      pad(out, indent);
      out.push_str("Doc.BreakParent");
    }
    Doc::Group(group) => {
      pad(out, indent);
      if let Some(options) = group.options {
        out.push_str("Doc.ConditionalGroup(\n");
        for (at, option) in options.iter().enumerate() {
          serialize_into(*option, out, indent + 1, None);
          if at < options.len() - 1 {
            out.push_str(",\n");
          }
        }
        out.push('\n');
        pad(out, indent);
        out.push(')');
        return;
      }
      out.push_str(if group.id.is_some() { "Doc.GroupWithId(\n" } else { "Doc.Group(\n" });
      if let Some(id) = group.id {
        pad(out, indent + 1);
        out.push_str(&format!("\"{id}\",\n"));
      }
      serialize_into(group.contents.get(), out, indent + 1, Some(doc));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::Concat(concat) => {
      let skip = match parent {
        Some(Doc::Group(group)) => group.contents.get() == doc,
        Some(Doc::Indent(contents) | Doc::ForceFlat(contents)) => contents.get() == doc,
        _ => false,
      };
      let items = concat.items.borrow();
      if !skip {
        pad(out, indent);
        out.push_str("Doc.Concat(");
        if !items.is_empty() {
          out.push('\n');
        }
      }
      for (at, item) in items.iter().enumerate() {
        serialize_into(*item, out, if skip { indent } else { indent + 1 }, None);
        if at < items.len() - 1 {
          out.push_str(",\n");
        }
      }
      if !skip {
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
    }
    Doc::Indent(contents) | Doc::ForceFlat(contents) => {
      pad(out, indent);
      out.push_str(if matches!(doc, Doc::Indent(_)) {
        "Doc.Indent(\n"
      } else {
        "Doc.ForceFlat(\n"
      });
      serialize_into(contents.get(), out, indent + 1, Some(doc));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::IfBreak(if_break) if if_break.indent_if_break => {
      pad(out, indent);
      out.push_str("Doc.IndentIfBreak(\n");
      serialize_into(if_break.flat_contents, out, indent + 1, Some(doc));
      out.push_str(",\n");
      pad(out, indent + 1);
      out.push_str(&format!("\"{}\"", if_break.id.unwrap_or_default()));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::IfBreak(if_break) => {
      pad(out, indent);
      out.push_str("Doc.IfBreak(\n");
      serialize_into(if_break.break_contents, out, indent + 1, Some(doc));
      out.push_str(",\n");
      serialize_into(if_break.flat_contents, out, indent + 1, Some(doc));
      if let Some(id) = if_break.id {
        out.push_str(",\n");
        pad(out, indent + 1);
        out.push_str(&format!("\"{id}\""));
      }
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::LeadingComment(comment, kind) => {
      pad(out, indent);
      out.push_str(&format!("Doc.LeadingComment(\"{comment}\", CommentType.{kind:?})"));
    }
    Doc::TrailingComment(comment, kind) => {
      pad(out, indent);
      out.push_str(&format!("Doc.TrailingComment(\"{comment}\", CommentType.{kind:?})"));
    }
    Doc::Region(text, is_end) => {
      pad(out, indent);
      out
        .push_str(&format!("Doc.{}(\"{text}\")", if is_end { "EndRegion" } else { "BeginRegion" }));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn print_doc(doc: Doc<'_>, width: usize) -> String {
    let mut out = String::new();
    let options = PrintOptions {
      width,
      indent_size: 4,
      use_tabs: false,
      end_of_line: "\n",
      trim_initial_lines: true,
    };
    print(doc, &options, &mut out);
    out
  }

  #[test]
  fn groups_break_when_too_wide() {
    let bump = Bump::new();
    let d = Docs::new(&bump);
    let make = || {
      d.group_of([
        Doc::Text("call("),
        d.indent_of([Doc::SOFT_LINE, Doc::Text("first,"), Doc::LINE, Doc::Text("second")]),
        Doc::SOFT_LINE,
        Doc::Text(")"),
      ])
    };
    assert_eq!(print_doc(make(), 100), "call(first, second)\n");
    assert_eq!(print_doc(make(), 10), "call(\n    first,\n    second\n)\n");
  }

  #[test]
  fn hard_lines_break_groups() {
    let bump = Bump::new();
    let d = Docs::new(&bump);
    let doc =
      d.group_of([Doc::Text("a"), Doc::LINE, Doc::Text("b"), Doc::HARD_LINE, Doc::Text("c")]);
    assert_eq!(print_doc(doc, 100), "a\nb\nc\n");
  }

  #[test]
  fn trailing_comments_move_the_next_text_down() {
    let bump = Bump::new();
    let d = Docs::new(&bump);
    let doc = d.concat([
      Doc::Text("a"),
      Doc::TrailingComment("// c", CommentType::SingleLine),
      Doc::Text(" "),
      Doc::Text("b"),
    ]);
    assert_eq!(print_doc(doc, 100), "a // c\nb\n");
  }
}
