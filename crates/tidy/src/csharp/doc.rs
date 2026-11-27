//! CSharpier's docs (`DocTypes`) and its printer (`DocPrinter`, `DocFitter` and `PropagateBreaks`), ported as they are:
//! CSharpier's printer differs from Prettier's, with comments, directives, regions and trimming of its own.
//!
//! Docs live in a bump arena. As in CSharpier, the printers change some docs after they make them: the contents of a
//! concat, an indent or a group, and whether a group breaks.

use bumpalo::Bump;
use bumpalo::collections::Vec as BumpVec;
use std::cell::Cell;

/// A group identifier: a dense index into `Printer::group_modes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupId(pub(crate) u32);

impl GroupId {
  pub const NONE: GroupId = GroupId(NONE);
}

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
  items: Cell<&'a [Cell<Doc<'a>>]>,
  /// Whether the printer has compiled it.
  compiled: Cell<bool>,
}

impl std::fmt::Debug for Concat<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_list().entries(self.items().iter().map(Cell::get)).finish()
  }
}

impl<'a> Concat<'a> {
  pub fn items(&self) -> &'a [Cell<Doc<'a>>] {
    self.items.get()
  }

  pub fn len(&self) -> usize {
    self.items().len()
  }

  pub fn is_empty(&self) -> bool {
    self.items().is_empty()
  }

  pub fn get(&self, index: usize) -> Doc<'a> {
    self.items()[index].get()
  }

  pub fn last(&self) -> Option<Doc<'a>> {
    self.items().last().map(Cell::get)
  }

  pub fn remove(&self, index: usize) -> Doc<'a> {
    let items = self.items();
    let doc = items[index].get();
    for at in index..items.len() - 1 {
      items[at].set(items[at + 1].get());
    }
    self.items.set(&items[..items.len() - 1]);
    doc
  }
}

/// `Group`, or a `ConditionalGroup` if it has options.
pub struct Group<'a> {
  pub contents: Cell<Doc<'a>>,
  pub broken: Cell<bool>,
  /// Where the printer's compiled doc has it, or `NONE`: whether `PropagateBreaks` has been through it, its
  /// `alreadyVisitedSet`.
  compiled: Cell<u32>,
  pub id: Option<GroupId>,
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
  pub id: Option<GroupId>,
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
  pub fn concat<const N: usize>(self, docs: [Doc<'a>; N]) -> Doc<'a> {
    match N {
      0 => Doc::Null,
      1 => docs[0],
      _ => {
        let (concat, items) =
          self.bump.alloc((Concat { items: Cell::new(&[]), compiled: Cell::new(false) }, docs));
        concat.items.set(Cell::from_mut(&mut items[..]).as_slice_of_cells());
        Doc::Concat(concat)
      }
    }
  }

  pub fn concat_iter<I>(self, docs: I) -> Doc<'a>
  where
    I: IntoIterator<Item = Doc<'a>>,
    I::IntoIter: ExactSizeIterator,
  {
    let mut docs = docs.into_iter();
    match docs.len() {
      0 => Doc::Null,
      1 => docs.next().unwrap(),
      _ => self.concat_slice(self.bump.alloc_slice_fill_iter(docs)),
    }
  }

  fn concat_slice(self, items: &'a mut [Doc<'a>]) -> Doc<'a> {
    Doc::Concat(self.bump.alloc(Concat {
      items: Cell::new(Cell::from_mut(items).as_slice_of_cells()),
      compiled: Cell::new(false),
    }))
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
      _ => self.concat_slice(items.into_bump_slice_mut()),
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
  pub fn group_with_id_of<const N: usize>(self, id: GroupId, docs: [Doc<'a>; N]) -> Doc<'a> {
    let contents = self.concat(docs);
    self.group_with_id(Some(id), contents)
  }

  /// `Doc.Group`.
  pub fn group(self, contents: Doc<'a>) -> Doc<'a> {
    self.group_with_id(None, contents)
  }

  /// `Doc.Group` of a concat.
  pub fn group_of<const N: usize>(self, docs: [Doc<'a>; N]) -> Doc<'a> {
    let contents = self.concat(docs);
    self.group(contents)
  }

  /// `Doc.GroupWithId`.
  pub fn group_with_id(self, id: Option<GroupId>, contents: Doc<'a>) -> Doc<'a> {
    Doc::Group(self.bump.alloc(Group {
      contents: Cell::new(contents),
      broken: Cell::new(false),
      compiled: Cell::new(NONE),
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
      compiled: Cell::new(NONE),
      id: None,
      options: Some(options),
    }))
  }

  /// `Doc.Indent`.
  pub fn indent(self, contents: Doc<'a>) -> Doc<'a> {
    Doc::Indent(self.bump.alloc(Cell::new(contents)))
  }

  /// `Doc.Indent` of a concat.
  pub fn indent_of<const N: usize>(self, docs: [Doc<'a>; N]) -> Doc<'a> {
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
    id: Option<GroupId>,
  ) -> Doc<'a> {
    Doc::IfBreak(self.bump.alloc(IfBreak {
      break_contents,
      flat_contents,
      id,
      indent_if_break: false,
    }))
  }

  /// `Doc.IndentIfBreak`.
  pub fn indent_if_break(self, contents: Doc<'a>, id: GroupId) -> Doc<'a> {
    let break_contents = self.indent(contents);
    Doc::IfBreak(self.bump.alloc(IfBreak {
      break_contents,
      flat_contents: contents,
      id: Some(id),
      indent_if_break: true,
    }))
  }

  /// `Doc.ForceFlat`.
  pub fn force_flat(
    self,
    docs: impl IntoIterator<Item = Doc<'a>, IntoIter: ExactSizeIterator>,
  ) -> Doc<'a> {
    let contents = self.concat_iter(docs);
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
    Doc::Concat(concat) => concat.items().iter().any(|it| contains_break(it.get())),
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
  remove_in_list(Cell::from_mut(docs).as_slice_of_cells(), &mut remove_next);
}

fn remove_in_list<'a>(docs: &[Cell<Doc<'a>>], remove_next: &mut bool) {
  for doc in docs {
    if doc.get().is_hard_line() {
      if *remove_next {
        doc.set(Doc::Null);
        return;
      }
      *remove_next = true;
    } else {
      remove_in_doc(doc.get(), remove_next);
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
      remove_in_list(concat.items(), remove_next);
    }
    _ => {}
  }
}

// ───────────────────────────── widths ─────────────────────────────

/// CSharpier's `GetPrintedWidth`: two for wide characters of East Asian scripts, one for each UTF-16 unit otherwise.
#[inline]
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
    match text.bytes().position(|it| matches!(it, b'\r' | b'\n')) {
      Some(at) => {
        let skip = if text.as_bytes()[at..].starts_with(b"\r\n") { 2 } else { 1 };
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
  // ASCII whitespace first, then the rest if a character above ASCII is at an end.
  let bytes = text.as_bytes();
  let is_space = |byte: u8| matches!(byte, b'\t'..=b'\r' | b' ');
  let mut start = 0;
  while start < bytes.len() && is_space(bytes[start]) {
    start += 1;
  }
  let mut end = bytes.len();
  while end > start && is_space(bytes[end - 1]) {
    end -= 1;
  }
  let text = &text[start..end];
  match (text.as_bytes().first(), text.as_bytes().last()) {
    (Some(first), Some(last)) if *first >= 0x80 || *last >= 0x80 => {
      text.trim_matches(is_dotnet_whitespace)
    }
    _ => text,
  }
}

/// .NET's `char.IsWhiteSpace`.
pub fn is_dotnet_whitespace(char: char) -> bool {
  matches!(char, '\t'..='\r' | ' ' | '\u{85}' | '\u{a0}')
    || (char as u32 > 0xff && char.is_whitespace())
}

// ───────────────────────────── PropagateBreaks ─────────────────────────────

/// No group id, and no op.
const NONE: u32 = u32::MAX;

/// An op of a doc compiled for the printer: the doc after `PropagateBreaks`, as a flat stream. A container's contents
/// are the ops after it, up to `len` ops from it; concats are gone, and texts next to each other are one run.
///
/// CSharpier's `DocPrinter` and `DocFitter` walk the tree of docs, a command for each doc; here they walk ranges of
/// ops, and measure each run of texts once, which prints and measures the same. `PropagateBreaks` compiles the doc
/// as it walks it, so the tree is walked once.
#[derive(Clone, Copy, Debug)]
enum Op {
  /// `Compiled::runs[run]`.
  Text(u32),
  /// `Compiled::texts[text]`.
  Directive(u32),
  Line(Line),
  Trim,
  Group {
    len: u32,
    id: u32,
    broken: bool,
  },
  /// A group without lines, `IfBreak`s, ids or comments: it prints the same in any mode, and its contents are
  /// walked in place. All it does is `shouldRemeasure = false`, as `ProcessGroup` does whatever it chooses.
  Plain {
    len: u32,
  },
  /// A conditional group, whose contents are a `Part` for each of its options, in any order: where each is, and its
  /// contents, are in `Compiled::parts` from `parts` on.
  Conditional {
    len: u32,
    parts: u32,
    broken: bool,
  },
  Part {
    len: u32,
  },
  Indent {
    len: u32,
  },
  /// Its break contents, then its flat contents from `flat` on.
  IfBreak {
    len: u32,
    flat: u32,
    id: u32,
  },
  ForceFlat {
    len: u32,
  },
  AlwaysFits {
    len: u32,
  },
  LeadingComment(u32, CommentType),
  TrailingComment(u32),
  /// `Doc.BeginRegion`, or `Doc.EndRegion` if `true`.
  Region(u32, bool),
  /// The group at this index, again: a group in the tree twice is compiled once, as `PropagateBreaks` visits it once.
  Ref(u32),
}

const _: () = assert!(std::mem::size_of::<Op>() <= 16);

impl Op {
  /// How many ops it takes, with its contents.
  fn len(self) -> u32 {
    match self {
      Op::Group { len, .. }
      | Op::Plain { len }
      | Op::Conditional { len, .. }
      | Op::Part { len }
      | Op::Indent { len }
      | Op::IfBreak { len, .. }
      | Op::ForceFlat { len }
      | Op::AlwaysFits { len } => len,
      _ => 1,
    }
  }

  fn set_len(&mut self, new: u32) {
    match self {
      Op::Group { len, .. }
      | Op::Plain { len }
      | Op::Conditional { len, .. }
      | Op::Part { len }
      | Op::Indent { len }
      | Op::IfBreak { len, .. }
      | Op::ForceFlat { len }
      | Op::AlwaysFits { len } => *len = new,
      _ => unreachable!(),
    }
  }
}

/// Texts next to each other, measured once: they print and measure as their concatenation does.
#[derive(Clone, Copy, Debug)]
struct Run {
  /// Byte range in `Compiled::text_buf`.
  start: u32,
  /// Its length in bytes, CSharpier's `outputLength`.
  len: u32,
  /// `GetPrintedWidth`.
  width: u32,
  /// The spaces and tabs at its end, and whether that is all of it.
  trailing: u32,
  blank: bool,
}

/// A compiled doc.
#[derive(Default)]
struct Compiled<'a> {
  ops: Vec<Op>,
  runs: Vec<Run>,
  /// Contiguous text storage for runs, so `Printer::process_run` copies each run in one `push_str`.
  text_buf: String,
  texts: Vec<&'a str>,
  /// For each conditional group: how many options it has, the `Part` of its contents, and the `Part` of each option.
  parts: Vec<u32>,
  /// One past the largest `GroupId` seen, to size `Printer::group_modes`.
  id_count: u32,
  /// How many ops have been made that a group's mode changes: what makes a group not `Plain`.
  effects: u32,
  /// Whether every text is ASCII, so its width is its length.
  ascii: bool,
}

enum Frame<'a> {
  Doc(Doc<'a>),
  /// Ends the container at this index.
  Close(u32),
  /// Starts the flat contents of the `IfBreak` at this index.
  Flat(u32),
  /// An option of a conditional group, or its contents if `NONE`, and its place in `Compiled::parts`.
  Part(&'a Group<'a>, u32, u32),
}

/// The state of `PropagateBreaks`.
struct Propagate<'a, 'g> {
  groups: &'g mut Vec<&'a Group<'a>>,
  force_flat: usize,
  can_skip_break: bool,
  string_count: usize,
  string_count_at_last_hard_line: usize,
}

impl Propagate<'_, '_> {
  /// `BreakParentGroup`.
  fn break_parent(&self) {
    if let Some(parent) = self.groups.last()
      && parent.options.is_none()
    {
      parent.broken.set(true);
    }
  }
}

/// `PropagateBreaks.RunOn`, for the serializer: breaks the groups around hard lines, and turns the lines inside
/// `ForceFlat` into spaces.
#[cfg(tidy_bench)]
pub fn propagate_breaks(document: Doc<'_>) {
  Compiled::default().propagate_breaks(document, &mut Vec::new(), &mut Vec::new());
}

impl<'a> Compiled<'a> {
  fn clear(&mut self) {
    self.ops.clear();
    self.runs.clear();
    self.text_buf.clear();
    self.texts.clear();
    self.parts.clear();
    self.id_count = 0;
    self.effects = 0;
  }

  #[inline(always)]
  fn id(&mut self, id: Option<GroupId>) -> u32 {
    match id {
      None => NONE,
      Some(GroupId(id)) => {
        if id != NONE && id >= self.id_count {
          self.id_count = id + 1;
        }
        id
      }
    }
  }

  #[inline]
  fn push(&mut self, op: Op) -> u32 {
    self.ops.push(op);
    self.ops.len() as u32 - 1
  }

  /// Ends the container at `at`.
  #[inline]
  fn close(&mut self, at: u32) {
    let len = self.ops.len() as u32 - at;
    self.ops[at as usize].set_len(len);
  }

  /// Appends non-empty `text` to the current run (or starts a new run) and returns whether a run
  /// remains open. A standalone `" "` at the start of a run is kept isolated because
  /// `Printer::process_run` skips a leading `" "` when `new_line_next_string_value && skip_next_new_line`.
  #[inline(always)]
  fn text(&mut self, text: &'a str, run_open: bool) -> bool {
    let bytes = text.as_bytes();
    let len = bytes.len() as u32;
    let (trailing, blank) = match bytes.last() {
      Some(b' ' | b'\t') => {
        let mut trailing = 0u32;
        let mut i = bytes.len();
        while i > 0 && matches!(bytes[i - 1], b' ' | b'\t') {
          i -= 1;
          trailing += 1;
        }
        (trailing, i == 0)
      }
      Some(_) => (0, false),
      None => (0, true),
    };
    let width = if self.ascii { len } else { width(text) as u32 };
    let start = self.text_buf.len() as u32;
    self.text_buf.push_str(text);
    if run_open {
      let run = self.runs.last_mut().unwrap();
      run.len += len;
      run.width += width;
      run.trailing = if blank { run.trailing + trailing } else { trailing };
      run.blank &= blank;
      true
    } else {
      self.runs.push(Run { start, len, width, trailing, blank });
      self.push(Op::Text(self.runs.len() as u32 - 1));
      bytes != b" "
    }
  }

  /// The op of a leaf doc, which isn't a text, a concat or a container.
  fn leaf(&mut self, doc: Doc<'a>) {
    if matches!(doc, Doc::Line(_) | Doc::LeadingComment(..) | Doc::TrailingComment(..)) {
      self.effects += 1;
    }
    let op = match doc {
      Doc::Line(line) => Op::Line(line),
      Doc::Trim => Op::Trim,
      Doc::Directive(text) => {
        self.texts.push(text);
        Op::Directive(self.texts.len() as u32 - 1)
      }
      Doc::LeadingComment(text, kind) => {
        self.texts.push(text);
        Op::LeadingComment(self.texts.len() as u32 - 1, kind)
      }
      Doc::TrailingComment(text, _) => {
        self.texts.push(text);
        Op::TrailingComment(self.texts.len() as u32 - 1)
      }
      Doc::Region(text, is_end) => {
        self.texts.push(text);
        Op::Region(self.texts.len() as u32 - 1, is_end)
      }
      _ => unreachable!(),
    };
    self.push(op);
  }

  /// Room in `parts` for a conditional group of `count` options.
  fn reserve_parts(&mut self, count: usize) -> u32 {
    let at = self.parts.len() as u32;
    self.parts.push(count as u32);
    self.parts.extend(std::iter::repeat_n(NONE, count + 1));
    at
  }

  /// `PropagateBreaks.RunOn`, which compiles `document` as it walks it. False if the ops it made may not be those of
  /// the doc it leaves, which `compile` then makes again.
  fn propagate_breaks(
    &mut self,
    document: Doc<'a>,
    stack: &mut Vec<Frame<'a>>,
    groups: &mut Vec<&'a Group<'a>>,
  ) -> bool {
    let mut state = Propagate {
      groups,
      force_flat: 0,
      can_skip_break: false,
      string_count: 0,
      string_count_at_last_hard_line: 0,
    };
    let mut exact = true;
    let mut run_open = false;
    self.propagate_walk(document, &mut state, stack, &mut run_open, &mut exact);
    exact
  }

  fn propagate_walk(
    &mut self,
    doc: Doc<'a>,
    state: &mut Propagate<'a, '_>,
    stack: &mut Vec<Frame<'a>>,
    run_open: &mut bool,
    exact: &mut bool,
  ) {
    match doc {
      Doc::Null => {}
      Doc::Text(text) => {
        state.can_skip_break = false;
        if !text.is_empty() {
          state.string_count += 1;
          *run_open = self.text(text, *run_open);
        }
      }
      Doc::Concat(concat) => {
        let items = concat.items();
        if state.force_flat > 0 {
          for item in items {
            if let Doc::Line(line) = item.get()
              && line != Line::Literal
            {
              item.set(Doc::Text(if line == Line::Soft { "" } else { " " }));
              // The ops made for it before have the line.
              *exact &= !concat.compiled.get();
            }
          }
        }
        concat.compiled.set(true);
        for item in items {
          match item.get() {
            Doc::Null => {}
            Doc::Text(text) => {
              state.can_skip_break = false;
              if !text.is_empty() {
                state.string_count += 1;
                *run_open = self.text(text, *run_open);
              }
            }
            other => self.propagate_walk(other, state, stack, run_open, exact),
          }
        }
      }
      Doc::Line(line) => {
        if line.is_hard() && (state.force_flat == 0 || line == Line::Literal) {
          let at_start = state.string_count == state.string_count_at_last_hard_line;
          if line.is_for_trivia() && (at_start || state.can_skip_break) {
            if !at_start && state.groups.len() > 1 {
              let next = state.groups.pop().unwrap();
              state.groups.last().unwrap().broken.set(true);
              state.groups.push(next);
            }
          } else {
            state.break_parent();
          }
          if line.is_hard_line() {
            state.string_count_at_last_hard_line = state.string_count;
          }
        }
        self.push(Op::Line(line));
        self.effects += 1;
        *run_open = false;
      }
      Doc::Group(group) => {
        state.can_skip_break = true;
        let compiled = group.compiled.get();
        if compiled != NONE {
          // Visited: `OnExit` right away.
          state.can_skip_break = false;
          if group.broken.get() {
            state.break_parent();
          }
          if !matches!(self.ops[compiled as usize], Op::Plain { .. }) {
            self.effects += 1;
          }
          self.push(Op::Ref(compiled));
          *run_open = false;
          return;
        }
        state.groups.push(group);
        let contents = group.contents.get();
        let (at, effects) = match group.options {
          None => {
            let id = self.id(group.id);
            if id != NONE {
              self.effects += 1;
            }
            let at = self.push(Op::Group { len: 0, id, broken: false });
            group.compiled.set(at);
            let effects = self.effects;
            *run_open = false;
            self.propagate_walk(contents, state, stack, run_open, exact);
            (at, effects)
          }
          Some(options) => {
            *exact &= options[0] == contents;
            self.effects += 1;
            let parts = self.reserve_parts(options.len());
            let at = self.push(Op::Conditional { len: 0, parts, broken: false });
            group.compiled.set(at);
            let effects = self.effects;
            // Walked in reverse order, so the last option is walked first, as in CSharpier.
            for option in (0..options.len() as u32).rev() {
              let part_at = self.push(Op::Part { len: 0 });
              let slot = parts + 2 + option;
              self.parts[slot as usize] = part_at;
              if option == 0 {
                self.parts[slot as usize - 1] = part_at;
              }
              *run_open = false;
              self.propagate_walk(options[option as usize], state, stack, run_open, exact);
              self.close(part_at);
            }
            (at, effects)
          }
        };
        state.can_skip_break = false;
        state.groups.pop();
        let is_broken = group.broken.get();
        if is_broken {
          state.break_parent();
        }
        self.close(at);
        let op = &mut self.ops[at as usize];
        match op {
          Op::Group { id: NONE, len, .. } if self.effects == effects => {
            *op = Op::Plain { len: *len }
          }
          Op::Group { broken, .. } | Op::Conditional { broken, .. } => *broken = is_broken,
          _ => {}
        }
        *run_open = false;
      }
      Doc::Indent(contents) => {
        let at = self.push(Op::Indent { len: 0 });
        *run_open = false;
        self.propagate_walk(contents.get(), state, stack, run_open, exact);
        self.close(at);
        *run_open = false;
      }
      Doc::IfBreak(if_break) => {
        let id = self.id(if_break.id);
        self.effects += 1;
        let at = self.push(Op::IfBreak { len: 0, flat: 0, id });
        *run_open = false;
        self.propagate_walk(if_break.break_contents, state, stack, run_open, exact);
        let flat = self.ops.len() as u32 - at;
        if let Op::IfBreak { flat: slot, .. } = &mut self.ops[at as usize] {
          *slot = flat;
        }
        *run_open = false;
        self.propagate_walk(if_break.flat_contents, state, stack, run_open, exact);
        self.close(at);
        *run_open = false;
      }
      Doc::ForceFlat(contents) => {
        state.force_flat += 1;
        let at = self.push(Op::ForceFlat { len: 0 });
        *run_open = false;
        self.propagate_walk(contents.get(), state, stack, run_open, exact);
        state.force_flat -= 1;
        self.close(at);
        *run_open = false;
      }
      Doc::AlwaysFits(contents) => {
        // `PropagateBreaks` doesn't look inside.
        let at = self.push(Op::AlwaysFits { len: 0 });
        *exact &= self.compile(contents.get(), stack, false);
        self.close(at);
        *run_open = false;
      }
      Doc::BreakParent => {
        if state.force_flat == 0 {
          state.break_parent();
        }
      }
      Doc::Trim
      | Doc::Directive(_)
      | Doc::LeadingComment(..)
      | Doc::TrailingComment(..)
      | Doc::Region(..) => {
        self.leaf(doc);
        *run_open = false;
      }
    }
  }

  /// Compiles `document` as it is, without `PropagateBreaks`, on top of `stack`. Groups are compiled again if
  /// `again`, the whole doc after `propagate_breaks`; otherwise there must be none, as in trivia, or it returns false.
  fn compile(&mut self, document: Doc<'a>, stack: &mut Vec<Frame<'a>>, again: bool) -> bool {
    let base = stack.len();
    let mut exact = true;
    let mut run_open = false;
    stack.push(Frame::Doc(document));
    while stack.len() > base {
      let doc = match stack.pop().unwrap() {
        Frame::Doc(doc) => doc,
        Frame::Close(at) => {
          self.close(at);
          run_open = false;
          continue;
        }
        Frame::Flat(at) => {
          let offset = self.ops.len() as u32 - at;
          if let Op::IfBreak { flat, .. } = &mut self.ops[at as usize] {
            *flat = offset;
          }
          run_open = false;
          continue;
        }
        Frame::Part(group, option, slot) => {
          let at = self.push(Op::Part { len: 0 });
          self.parts[slot as usize] = at;
          let options = group.options.unwrap();
          let doc = match option {
            NONE => {
              // The contents, and the options that are the contents.
              let contents = group.contents.get();
              for (x, option) in options.iter().enumerate() {
                if *option == contents {
                  self.parts[slot as usize + 1 + x] = at;
                }
              }
              contents
            }
            option => options[option as usize],
          };
          stack.push(Frame::Close(at));
          stack.push(Frame::Doc(doc));
          run_open = false;
          continue;
        }
      };
      match doc {
        Doc::Null | Doc::BreakParent => continue,
        Doc::Text(text) => {
          if !text.is_empty() {
            run_open = self.text(text, run_open);
          }
          continue;
        }
        Doc::Concat(concat) => {
          for item in concat.items().iter().rev() {
            if !item.get().is_null() {
              stack.push(Frame::Doc(item.get()));
            }
          }
          concat.compiled.set(true);
          continue;
        }
        Doc::Group(group) if !again => {
          exact = false;
          stack.push(Frame::Doc(group.contents.get()));
          continue;
        }
        Doc::Group(group) => {
          // Marked with `AGAIN`, over the marks of `propagate_breaks`.
          let compiled = group.compiled.get();
          if compiled != NONE && compiled & AGAIN != 0 {
            self.push(Op::Ref(compiled & !AGAIN));
          } else {
            let broken = group.broken.get();
            let contents = group.contents.get();
            match group.options {
              None => {
                let id = self.id(group.id);
                let at = self.push(Op::Group { len: 0, id, broken });
                group.compiled.set(at | AGAIN);
                stack.push(Frame::Close(at));
                stack.push(Frame::Doc(contents));
              }
              Some(options) => {
                let parts = self.reserve_parts(options.len());
                let at = self.push(Op::Conditional { len: 0, parts, broken });
                group.compiled.set(at | AGAIN);
                stack.push(Frame::Close(at));
                for (x, option) in options.iter().enumerate().rev() {
                  if *option != contents {
                    stack.push(Frame::Part(group, x as u32, parts + 2 + x as u32));
                  }
                }
                stack.push(Frame::Part(group, NONE, parts + 1));
              }
            }
          }
        }
        Doc::Indent(contents) => self.container(Op::Indent { len: 0 }, contents.get(), stack),
        Doc::ForceFlat(contents) => self.container(Op::ForceFlat { len: 0 }, contents.get(), stack),
        Doc::AlwaysFits(contents) => {
          self.container(Op::AlwaysFits { len: 0 }, contents.get(), stack)
        }
        Doc::IfBreak(if_break) => {
          let id = self.id(if_break.id);
          let at = self.push(Op::IfBreak { len: 0, flat: 0, id });
          stack.push(Frame::Close(at));
          stack.push(Frame::Doc(if_break.flat_contents));
          stack.push(Frame::Flat(at));
          stack.push(Frame::Doc(if_break.break_contents));
        }
        Doc::Line(_)
        | Doc::Trim
        | Doc::Directive(_)
        | Doc::LeadingComment(..)
        | Doc::TrailingComment(..)
        | Doc::Region(..) => self.leaf(doc),
      }
      run_open = false;
    }
    exact
  }

  fn container(&mut self, op: Op, contents: Doc<'a>, stack: &mut Vec<Frame<'a>>) {
    let at = self.push(op);
    stack.push(Frame::Close(at));
    stack.push(Frame::Doc(contents));
  }

  /// The contents of the container at `at`.
  fn contents(&self, at: u32) -> (u32, u32) {
    (at + 1, at + self.ops[at as usize].len())
  }

  /// The contents of the `Part` in `parts[slot]`.
  fn part(&self, slot: u32) -> (u32, u32) {
    self.contents(self.parts[slot as usize])
  }
}

/// Marks a group that `compile` has compiled again.
const AGAIN: u32 = 1 << 31;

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

/// Ops `start..end` to print in `mode`, CSharpier's `PrintCommand`.
#[derive(Clone, Copy)]
struct Command {
  start: u32,
  end: u32,
  indent: u32,
  mode: Mode,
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
  groups: Vec<&'static Group<'static>>,
  frames: Vec<Frame<'static>>,
  compiled: Compiled<'static>,
  remaining: Vec<Command>,
  scratch: Vec<Command>,
  group_modes: Vec<Option<Mode>>,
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

/// `DocPrinter.Print`: propagates breaks, then prints `document`. `ascii` if all its texts are, which saves
/// measuring them.
pub fn print(document: Doc<'_>, options: &PrintOptions<'_>, ascii: bool, output: &mut String) {
  let mut buffers = BUFFERS.take();
  let old = std::mem::take(&mut buffers.compiled);
  let mut compiled = Compiled {
    ops: old.ops,
    runs: old.runs,
    text_buf: old.text_buf,
    texts: recycle(old.texts),
    parts: old.parts,
    id_count: 0,
    effects: 0,
    ascii: false,
  };
  compiled.clear();
  compiled.ascii = ascii;
  let mut frames = recycle(buffers.frames);
  let mut groups = recycle(buffers.groups);
  if !compiled.propagate_breaks(document, &mut frames, &mut groups) {
    compiled.clear();
    compiled.compile(document, &mut frames, true);
  }
  buffers.frames = recycle(frames);
  buffers.groups = recycle(groups);

  let indents = match buffers.indents.take() {
    Some(indents)
      if indents.use_tabs == options.use_tabs && indents.size == options.indent_size =>
    {
      indents
    }
    _ => Indents::new(options.use_tabs, options.indent_size),
  };
  let mut remaining = std::mem::take(&mut buffers.remaining);
  remaining.clear();
  remaining.push(Command {
    start: 0,
    end: compiled.ops.len() as u32,
    indent: 0,
    mode: Mode::Break,
  });
  let mut group_modes = std::mem::take(&mut buffers.group_modes);
  group_modes.clear();
  group_modes.resize(compiled.id_count as usize, None);
  buffers.region_indents.clear();
  let mut printer = Printer {
    code: &compiled,
    remaining,
    group_modes,
    current_width: 0,
    output,
    should_remeasure: false,
    new_line_next_string_value: false,
    skip_next_new_line: false,
    options,
    indents,
    region_indents: std::mem::take(&mut buffers.region_indents),
    scratch: std::mem::take(&mut buffers.scratch),
  };
  while let Some(command) = printer.remaining.pop() {
    printer.process(command);
  }
  buffers.remaining = printer.remaining;
  buffers.scratch = printer.scratch;
  buffers.group_modes = printer.group_modes;
  buffers.region_indents = printer.region_indents;
  buffers.indents = Some(printer.indents);
  let output = printer.output;
  let end = output.trim_end_matches(['\r', '\n']).len();
  output.truncate(end);
  output.push_str(options.end_of_line);
  if options.trim_initial_lines {
    let start = output.len() - output.trim_start_matches(['\n', '\r']).len();
    output.drain(..start);
  }
  buffers.compiled = Compiled {
    ops: compiled.ops,
    runs: compiled.runs,
    text_buf: compiled.text_buf,
    texts: recycle(compiled.texts),
    parts: compiled.parts,
    id_count: 0,
    effects: 0,
    ascii: false,
  };
  BUFFERS.set(buffers);
}

struct Printer<'a, 'o, 'e> {
  code: &'o Compiled<'a>,
  remaining: Vec<Command>,
  group_modes: Vec<Option<Mode>>,
  current_width: isize,
  output: &'o mut String,
  should_remeasure: bool,
  new_line_next_string_value: bool,
  skip_next_new_line: bool,
  options: &'o PrintOptions<'e>,
  indents: Indents,
  region_indents: Vec<u32>,
  scratch: Vec<Command>,
}

/// `TrimTrailingWhitespace`: the number of spaces and tabs it took off the end.
fn trim_trailing_whitespace(output: &mut String) -> usize {
  let end = without_trailing_whitespace(output);
  let trimmed = output.len() - end;
  output.truncate(end);
  trimmed
}

/// The length of `output` without the spaces and tabs at its end.
fn without_trailing_whitespace(output: &str) -> usize {
  let bytes = output.as_bytes();
  let mut end = bytes.len();
  while end > 0 && matches!(bytes[end - 1], b' ' | b'\t') {
    end -= 1;
  }
  end
}

fn ends_with_new_line_and_whitespace(output: &str) -> bool {
  let end = without_trailing_whitespace(output);
  end > 0 && output.as_bytes()[end - 1] == b'\n'
}

impl Printer<'_, '_, '_> {
  fn push(&mut self, (start, end): (u32, u32), mode: Mode, indent: u32) {
    if start < end {
      self.remaining.push(Command { start, end, indent, mode });
    }
  }

  fn indent_value(&self, indent: u32) -> &str {
    &self.indents.list[indent as usize].value
  }

  fn indent_length(&self, indent: u32) -> usize {
    self.indents.list[indent as usize].length
  }

  /// Prints the ops of `command` up to the first container, which pushes the rest.
  fn process(&mut self, command: Command) {
    let Command { mut start, end, indent, mode } = command;
    let code = self.code;
    let ops = code.ops.as_slice();
    while start < end {
      let mut at = start;
      let mut op = ops[at as usize];
      let in_place = if let Op::Ref(target) = op {
        at = target;
        op = ops[at as usize];
        start += 1;
        false
      } else {
        true
      };
      match op {
        Op::Text(run) => {
          if in_place {
            start += 1;
          }
          self.process_run(code.runs[run as usize], indent);
        }
        Op::Line(line) => {
          if in_place {
            start += 1;
          }
          self.process_line(line, mode, indent);
        }
        Op::Plain { .. } if in_place => {
          start += 1;
          self.should_remeasure = false;
        }
        Op::Group { id: NONE, broken: false, .. }
          if in_place && matches!(mode, Mode::Flat | Mode::ForceFlat) && !self.should_remeasure =>
        {
          start += 1;
        }
        Op::AlwaysFits { .. } | Op::Part { .. } if in_place => {
          start += 1;
        }
        Op::Directive(text) => {
          if in_place {
            start += 1;
          }
          self.process_string(code.texts[text as usize], indent);
        }
        Op::Trim => {
          if in_place {
            start += 1;
          }
          self.current_width -= trim_trailing_whitespace(self.output) as isize;
          self.new_line_next_string_value = false;
        }
        Op::LeadingComment(comment, kind) => {
          if in_place {
            start += 1;
          }
          trim_trailing_whitespace(self.output);
          if (!self.output.is_empty() && !self.output.ends_with('\n'))
            || self.new_line_next_string_value
          {
            self.output.push_str(self.options.end_of_line);
          }
          self.append_comment(code.texts[comment as usize], kind, indent);
          self.current_width = self.indent_length(indent) as isize;
          self.new_line_next_string_value = false;
          self.skip_next_new_line = false;
        }
        Op::TrailingComment(comment) => {
          if in_place {
            start += 1;
          }
          trim_trailing_whitespace(self.output);
          self.output.push(' ');
          self.output.push_str(code.texts[comment as usize]);
          self.current_width = self.indent_length(indent) as isize;
          if mode != Mode::ForceFlat {
            self.new_line_next_string_value = true;
            self.skip_next_new_line = true;
          }
        }
        Op::Region(text, is_end) => {
          if in_place {
            start += 1;
          }
          let at = if is_end { self.region_indents.pop().unwrap_or(indent) } else { indent };
          self.output.push_str(&self.indents.list[at as usize].value);
          if !is_end {
            self.region_indents.push(indent);
          }
          self.output.push_str(code.texts[text as usize]);
        }
        Op::Group { len, .. } | Op::Conditional { len, .. } => {
          if in_place {
            start += len;
          }
          self.push((start, end), mode, indent);
          self.process_group(at, op, mode, indent);
          return;
        }
        Op::Indent { len } => {
          if in_place {
            start += len;
          }
          self.push((start, end), mode, indent);
          let indent = self.indents.increase(indent);
          self.push((at + 1, at + len), mode, indent);
          return;
        }
        Op::IfBreak { len, flat, id } => {
          if in_place {
            start += len;
          }
          self.push((start, end), mode, indent);
          // CSharpier throws when an `IfBreak` comes before the group it targets; this can't.
          let group_mode = match id {
            NONE => mode,
            id => self.group_modes[id as usize].unwrap_or(mode),
          };
          let contents =
            if group_mode == Mode::Break { (at + 1, at + flat) } else { (at + flat, at + len) };
          self.push(contents, mode, indent);
          return;
        }
        Op::ForceFlat { len } => {
          if in_place {
            start += len;
          }
          self.push((start, end), mode, indent);
          self.push((at + 1, at + len), Mode::ForceFlat, indent);
          return;
        }
        Op::AlwaysFits { len } | Op::Part { len } => {
          self.push((start, end), mode, indent);
          self.push((at + 1, at + len), mode, indent);
          return;
        }
        Op::Plain { len } => {
          self.push((start, end), mode, indent);
          self.should_remeasure = false;
          self.push((at + 1, at + len), mode, indent);
          return;
        }
        Op::Ref(_) => unreachable!(),
      }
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

  /// The texts of a run, each as `ProcessString` prints it.
  #[inline]
  fn process_run(&mut self, run: Run, indent: u32) {
    let text = &self.code.text_buf[run.start as usize..(run.start + run.len) as usize];
    if !self.new_line_next_string_value {
      self.output.push_str(text);
      self.current_width += run.width as isize;
      return;
    }
    if self.skip_next_new_line && text == " " {
      return;
    }
    trim_trailing_whitespace(self.output);
    self.output.push_str(self.options.end_of_line);
    self.output.push_str(&self.indents.list[indent as usize].value);
    self.current_width = self.indent_length(indent) as isize;
    self.new_line_next_string_value = false;
    self.output.push_str(text);
    self.current_width += run.width as isize;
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

  fn process_group(&mut self, at: u32, op: Op, mode: Mode, indent: u32) {
    let code = self.code;
    let (contents, broken, id) = match op {
      Op::Group { id, broken, .. } => (code.contents(at), broken, id),
      Op::Conditional { broken, parts, .. } => (code.part(parts + 1), broken, NONE),
      _ => unreachable!(),
    };
    let (start, end) = contents;
    if matches!(mode, Mode::Flat | Mode::ForceFlat) && !self.should_remeasure {
      let mode = if broken { Mode::Break } else { mode };
      self.remaining.push(Command { start, end, indent, mode });
    } else {
      self.should_remeasure = false;
      let mut possible = Command { start, end, indent, mode: Mode::Flat };
      if !broken && self.fits(possible) {
        self.remaining.push(possible);
      } else if let Op::Conditional { parts, .. } = op {
        let count = code.parts[parts as usize];
        if broken {
          self.push(code.part(parts + 1 + count), Mode::Break, indent);
        } else {
          let mut found = false;
          for option in 1..count {
            let (start, end) = code.part(parts + 2 + option);
            possible = Command { start, end, indent, mode };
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
        self.remaining.push(Command { start, end, indent, mode: Mode::Break });
      }
    }
    if id != NONE {
      self.group_modes[id as usize] = Some(self.remaining.last().unwrap().mode);
    }
  }

  /// `DocFitter.Fits`.
  fn fits(&mut self, next: Command) -> bool {
    let code = self.code;
    let ops = code.ops.as_slice();
    let mut remaining_width = self.options.width as isize - self.current_width;
    let mut scratch = std::mem::take(&mut self.scratch);
    scratch.clear();
    let mut output_length: isize = 0;
    let mut trailing_whitespace: isize = 0;
    let mut return_false_if_more_strings_found = false;
    let mut cur = next;
    let mut x = 0;
    let result = loop {
      if cur.start >= cur.end {
        if let Some(popped) = scratch.pop() {
          cur = popped;
          continue;
        }
        if x < self.remaining.len() {
          x += 1;
          cur = self.remaining[self.remaining.len() - x];
          continue;
        }
        break remaining_width > 0;
      }
      let at_pos = cur.start;
      let mut op = ops[at_pos as usize];
      match op {
        Op::Plain { .. }
        | Op::Indent { .. }
        | Op::Part { .. }
        | Op::Group { id: NONE, broken: false, .. } => {
          cur.start = at_pos + 1;
          continue;
        }
        Op::ForceFlat { .. } if cur.mode == Mode::ForceFlat => {
          cur.start = at_pos + 1;
          continue;
        }
        Op::AlwaysFits { len } => {
          cur.start = at_pos + len;
          continue;
        }
        Op::Text(run) => {
          if remaining_width < 0 || return_false_if_more_strings_found {
            break false;
          }
          cur.start = at_pos + 1;
          let run = code.runs[run as usize];
          output_length += run.len as isize;
          trailing_whitespace = if run.blank {
            trailing_whitespace + run.trailing as isize
          } else {
            run.trailing as isize
          };
          remaining_width -= run.width as isize;
          continue;
        }
        _ => {}
      }
      if remaining_width < 0 {
        break false;
      }
      let at = if let Op::Ref(target) = op {
        cur.start = at_pos + 1;
        op = ops[target as usize];
        target
      } else {
        cur.start = at_pos + op.len();
        at_pos
      };
      let mode = cur.mode;
      match op {
        Op::Directive(_) | Op::AlwaysFits { .. } => {}
        Op::Text(run) => {
          if return_false_if_more_strings_found {
            break false;
          }
          let run = code.runs[run as usize];
          output_length += run.len as isize;
          trailing_whitespace = if run.blank {
            trailing_whitespace + run.trailing as isize
          } else {
            run.trailing as isize
          };
          remaining_width -= run.width as isize;
        }
        Op::Line(line) => {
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
        Op::Group { len, id, broken } => {
          let group_mode = if broken { Mode::Break } else { mode };
          if id != NONE {
            self.group_modes[id as usize] = Some(group_mode);
          }
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start: at + 1, end: at + len, indent: 0, mode: group_mode };
        }
        Op::Conditional { broken, parts, .. } => {
          let group_mode = if broken { Mode::Break } else { mode };
          let part = match group_mode {
            Mode::Break => parts + 1 + code.parts[parts as usize],
            _ => parts + 1,
          };
          let (start, end) = code.part(part);
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start, end, indent: 0, mode: group_mode };
        }
        Op::Indent { len } | Op::Part { len } | Op::Plain { len } => {
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start: at + 1, end: at + len, indent: 0, mode };
        }
        Op::IfBreak { len, flat, id } => {
          let if_break_mode = match id {
            NONE => mode,
            id => self.group_modes[id as usize].unwrap_or(mode),
          };
          let (start, end) =
            if if_break_mode == Mode::Break { (at + 1, at + flat) } else { (at + flat, at + len) };
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start, end, indent: 0, mode };
        }
        Op::Trim => {
          output_length -= trailing_whitespace;
          remaining_width += trailing_whitespace;
          trailing_whitespace = 0;
        }
        Op::LeadingComment(..) | Op::TrailingComment(..) => {
          if output_length > 0 && mode != Mode::ForceFlat {
            return_false_if_more_strings_found = true;
          }
        }
        Op::Region(..) => break false,
        Op::ForceFlat { len } => {
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start: at + 1, end: at + len, indent: 0, mode: Mode::ForceFlat };
        }
        Op::Ref(_) => unreachable!(),
      }
    };
    self.scratch = scratch;
    result
  }
}

// ───────────────────────────── DocSerializer ─────────────────────────────

/// `DocSerializer.Serialize`: the doc as CSharpier writes it, to compare with the oracle's `doc` command.
#[cfg(tidy_bench)]
pub fn serialize(doc: Doc<'_>, group_names: &[&str]) -> String {
  let mut out = String::new();
  serialize_into(doc, group_names, &mut out, 0, None);
  out
}

#[cfg(tidy_bench)]
fn serialize_into<'a>(
  doc: Doc<'a>,
  group_names: &[&str],
  out: &mut String,
  indent: usize,
  parent: Option<Doc<'a>>,
) {
  let pad = |out: &mut String, by: usize| out.extend(std::iter::repeat_n(' ', by * 4));
  let group_name = |id: GroupId| group_names.get(id.0 as usize).copied().unwrap_or("");
  match doc {
    Doc::Null => {
      pad(out, indent);
      out.push_str("Doc.Null");
    }
    Doc::AlwaysFits(contents) => {
      pad(out, indent);
      out.push_str("Doc.AlwaysFits(\n");
      serialize_into(contents.get(), group_names, out, indent + 1, Some(doc));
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
          serialize_into(*option, group_names, out, indent + 1, None);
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
        out.push_str(&format!("\"{}\",\n", group_name(id)));
      }
      serialize_into(group.contents.get(), group_names, out, indent + 1, Some(doc));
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
      let items = concat.items();
      if !skip {
        pad(out, indent);
        out.push_str("Doc.Concat(");
        if !items.is_empty() {
          out.push('\n');
        }
      }
      for (at, item) in items.iter().enumerate() {
        serialize_into(item.get(), group_names, out, if skip { indent } else { indent + 1 }, None);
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
      serialize_into(contents.get(), group_names, out, indent + 1, Some(doc));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::IfBreak(if_break) if if_break.indent_if_break => {
      pad(out, indent);
      out.push_str("Doc.IndentIfBreak(\n");
      serialize_into(if_break.flat_contents, group_names, out, indent + 1, Some(doc));
      out.push_str(",\n");
      pad(out, indent + 1);
      out.push_str(&format!("\"{}\"", if_break.id.map(group_name).unwrap_or_default()));
      out.push('\n');
      pad(out, indent);
      out.push(')');
    }
    Doc::IfBreak(if_break) => {
      pad(out, indent);
      out.push_str("Doc.IfBreak(\n");
      serialize_into(if_break.break_contents, group_names, out, indent + 1, Some(doc));
      out.push_str(",\n");
      serialize_into(if_break.flat_contents, group_names, out, indent + 1, Some(doc));
      if let Some(id) = if_break.id {
        out.push_str(",\n");
        pad(out, indent + 1);
        out.push_str(&format!("\"{}\"", group_name(id)));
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
    print(doc, &options, false, &mut out);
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
