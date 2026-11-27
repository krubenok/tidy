//! CSharpier's docs (`DocTypes`) and its printer (`DocPrinter`, `DocFitter` and `PropagateBreaks`), ported as they are:
//! CSharpier's printer differs from Prettier's, with comments, directives, regions and trimming of its own.
//!
//! The printers write a doc as a flat stream of ops, in order, as they walk the syntax tree: a container is opened,
//! its contents are written, and it is closed. Where CSharpier looks at a doc or changes it after making it, the
//! stream keeps track of what it needs as it is written, or the printers keep a doc to the side, as a piece that
//! is placed later, once or more.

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

/// A doc that the printers keep, to write or look at later: a leaf, or a piece of the stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
  LeadingComment(&'a str, CommentType),
  TrailingComment(&'a str, CommentType),
  /// `Doc.BeginRegion`, or `Doc.EndRegion` if `true`.
  Region(&'a str, bool),
  /// A doc written to the side of the stream.
  Piece(Piece),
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
}

/// A doc written to the side of the stream, which only calls reach: the ops `at..at + len`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
  at: u32,
  len: u32,
  /// Whether it has ops whose printing a group's mode changes.
  effects: bool,
}

/// A list of docs in the arena.
pub type Docs<'a> = BumpVec<'a, Doc<'a>>;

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

// ───────────────────────────── the stream ─────────────────────────────

/// No group id, and no op.
const NONE: u32 = u32::MAX;

/// A text in `Stream::buf`.
#[derive(Clone, Copy, Debug)]
struct Span {
  start: u32,
  len: u32,
}

/// Texts next to each other, measured once: they print and measure as their concatenation does.
#[derive(Clone, Copy, Debug)]
struct Run {
  /// Byte range in `Stream::buf`.
  start: u32,
  /// Its length in bytes, CSharpier's `outputLength`.
  len: u32,
  /// `GetPrintedWidth`.
  width: u32,
}

/// An op of the flat stream that a doc is written as. A container's contents are the ops after it, up to `len` ops
/// from it; concats are gone, and texts next to each other are one run.
///
/// CSharpier's `DocPrinter` and `DocFitter` walk the tree of docs, a command for each doc; here they walk ranges of
/// ops, and measure each run of texts once, which prints and measures the same. A doc in the tree more than once is
/// written once, and called where it is again.
#[derive(Clone, Copy, Debug)]
enum Op {
  Text(Run),
  /// As `Text`, but ends with a space or tab that `Trim` can remove.
  Padded(Run),
  /// `Doc.Text("")`: it prints nothing, but `PropagateBreaks` sees it.
  Empty,
  Directive(Span),
  /// A line, and whether it is an item of a concat, which `PropagateBreaks` turns into a text in a `ForceFlat`.
  Line(Line, bool),
  Trim,
  BreakParent,
  Group {
    len: u32,
    id: u32,
    broken: bool,
    visited: bool,
  },
  /// A group without lines, `IfBreak`s, ids or comments: it prints the same in any mode, and its contents are
  /// walked in place. All it does is `shouldRemeasure = false`, as `ProcessGroup` does whatever it chooses.
  Plain {
    len: u32,
    broken: bool,
    visited: bool,
  },
  /// A conditional group, whose contents are a `Part` for each of its options, the first its contents.
  Conditional {
    len: u32,
    broken: bool,
    visited: bool,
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
  /// `IndentIfBreak`: its contents, indented if the group breaks.
  IndentIfBreak {
    len: u32,
    id: u32,
  },
  ForceFlat {
    len: u32,
  },
  AlwaysFits {
    len: u32,
  },
  LeadingComment(Span, CommentType),
  /// A trailing comment, and its type for the serializer.
  TrailingComment(Span, #[cfg_attr(not(tidy_bench), allow(dead_code))] CommentType),
  /// `Doc.BeginRegion`, or `Doc.EndRegion` if `true`.
  Region(Span, bool),
  /// The ops `at..at + len`, here.
  Call {
    at: u32,
    len: u32,
  },
  /// Ops that only calls reach.
  Detached {
    len: u32,
  },
  /// A concat, for the serializer only.
  Concat {
    len: u32,
  },
  /// `Doc.Null`, for the serializer only.
  Null,
  /// Nothing: a concat of one doc, for the serializer only.
  Hidden,
}

const _: () = assert!(std::mem::size_of::<Op>() <= 16);

impl Op {
  /// How many ops it takes, with its contents.
  fn len(self) -> u32 {
    match self {
      Op::Group { len, .. }
      | Op::Plain { len, .. }
      | Op::Conditional { len, .. }
      | Op::Part { len }
      | Op::Indent { len }
      | Op::IfBreak { len, .. }
      | Op::IndentIfBreak { len, .. }
      | Op::ForceFlat { len }
      | Op::AlwaysFits { len }
      | Op::Detached { len }
      | Op::Concat { len } => len,
      _ => 1,
    }
  }

  fn set_len(&mut self, new: u32) {
    match self {
      Op::Group { len, .. }
      | Op::Plain { len, .. }
      | Op::Conditional { len, .. }
      | Op::Part { len }
      | Op::Indent { len }
      | Op::IfBreak { len, .. }
      | Op::IndentIfBreak { len, .. }
      | Op::ForceFlat { len }
      | Op::AlwaysFits { len }
      | Op::Detached { len }
      | Op::Concat { len } => *len = new,
      _ => unreachable!("not a container"),
    }
  }
}

/// What a frame is: the items of a concat, the contents of a container, or the doc of a
/// `RemoveInitialDoubleHardLine`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
  /// `Doc.Concat`: none is `Doc.Null`, and one is itself.
  Concat,
  /// A concat that is one even with one doc or none: one whose items CSharpier removed.
  Kept,
  /// The contents of a container: more than one doc is a concat of them.
  Contents,
  /// One doc, as it is.
  Root,
}

/// What the stream knows of the docs of a concat or a container, while it keeps track: how many there are, and of the
/// last two.
#[derive(Clone, Copy, Debug)]
struct Frame {
  kind: Kind,
  count: u32,
  /// The op of the last doc, if it is a leaf.
  last: u32,
  last_line: bool,
  last_hard: bool,
  previous_hard: bool,
  /// Whether the last doc is a concat that ends with two hard lines.
  last_ends_with_two: bool,
  /// For the serializer, the op that becomes a `Concat`, `Hidden` or `Null` when the frame ends.
  marker: u32,
}

/// A `RemoveInitialDoubleHardLine` as the doc is written: it follows the first doc of each list down, and removes a
/// hard line that follows one.
#[derive(Clone, Copy, Debug)]
struct Scan {
  /// The depth of the frame it is in.
  depth: u32,
  remove_next: bool,
  /// Whether it is at the doc itself, not in a list.
  root: bool,
}

/// A doc written as a flat stream of ops.
#[derive(Default)]
pub(crate) struct Stream {
  ops: Vec<Op>,
  /// The texts of the ops, so a run prints with one `push_str`.
  buf: String,
  /// One past the largest `GroupId` seen, to size `Printer::group_modes`.
  id_count: u32,
  /// How many ops have been made that a group's mode changes: what makes a group not `Plain`.
  effects: u32,
  /// Whether every text is ASCII, so its width is its length.
  ascii: bool,
  /// Whether the last op is a run that the next text joins.
  run: bool,
  /// For the serializer: each text is an op of its own, and concats and nulls are ops.
  markers: bool,
  /// Whether it keeps track of frames: for the serializer, a `ForceFlat`, a scan, or `forced`.
  tracked: bool,
  /// Keeps track of frames, for `CompilationUnit`.
  pub(crate) forced: bool,
  frames: Vec<Frame>,
  scans: Vec<Scan>,
  /// How many `ForceFlat`s it is in.
  force_flat: u32,
  /// How many times a scan met a piece, which it can't follow: CSharpier's doc never does that there.
  #[cfg(tidy_bench)]
  pub(crate) missed: u32,
}

impl Stream {
  pub(crate) fn clear(&mut self, ascii: bool, markers: bool) {
    self.ops.clear();
    self.buf.clear();
    self.id_count = 0;
    self.effects = 0;
    self.ascii = ascii;
    self.run = false;
    self.markers = markers;
    self.forced = false;
    self.frames.clear();
    self.scans.clear();
    self.force_flat = 0;
    self.update();
  }

  #[inline]
  fn update(&mut self) {
    self.tracked = self.markers || self.forced || self.force_flat > 0 || !self.scans.is_empty();
  }

  /// Keeps track of frames from here on, if `forced`.
  pub(crate) fn force(&mut self, forced: bool) {
    self.forced = forced;
    self.update();
  }

  #[inline]
  fn push(&mut self, op: Op) -> u32 {
    self.run = false;
    self.ops.push(op);
    self.ops.len() as u32 - 1
  }

  fn span(&mut self, text: &str) -> Span {
    let start = self.buf.len() as u32;
    self.buf.push_str(text);
    Span { start, len: text.len() as u32 }
  }

  fn text_of(&self, span: Span) -> &str {
    &self.buf[span.start as usize..(span.start + span.len) as usize]
  }

  #[inline(always)]
  fn id(&mut self, id: GroupId) -> u32 {
    let GroupId(id) = id;
    if id != NONE && id >= self.id_count {
      self.id_count = id + 1;
    }
    id
  }

  // ───── keeping track ─────

  /// Notes a leaf that is written: what a scan does with it, and that it is the last doc of its frame. Returns
  /// whether a scan removes it, a hard line, which is then `Doc.Null`.
  #[inline]
  fn scan_leaf(&mut self, hard: bool) -> bool {
    let depth = self.frames.len() as u32;
    let mut hard = hard;
    let mut removed = false;
    let mut x = self.scans.len();
    while x > 0 {
      x -= 1;
      let scan = &mut self.scans[x];
      if scan.depth != depth {
        continue;
      }
      if scan.root || !hard {
        self.scans.remove(x);
      } else if scan.remove_next {
        removed = true;
        hard = false;
        self.scans.remove(x);
      } else {
        scan.remove_next = true;
      }
    }
    self.update();
    removed
  }

  /// Notes the last doc of the frame: a leaf at `at`, if it is one.
  #[inline]
  fn note(&mut self, at: u32, line: bool, hard: bool) {
    if let Some(top) = self.frames.last_mut() {
      top.count += 1;
      top.previous_hard = top.last_hard;
      top.last = at;
      top.last_line = line;
      top.last_hard = hard;
      top.last_ends_with_two = false;
    }
  }

  /// A container opens: a scan goes into a group, an indent or a concat, and stops at anything else.
  fn scan_open(&mut self, into: bool) {
    let depth = self.frames.len() as u32;
    let mut x = self.scans.len();
    while x > 0 {
      x -= 1;
      if self.scans[x].depth != depth {
        continue;
      }
      if into {
        self.scans[x].depth = depth + 1;
        self.scans[x].root = false;
      } else {
        self.scans.remove(x);
      }
    }
    self.update();
  }

  /// Starts a frame, if the stream keeps track: what `end` takes.
  #[inline]
  fn begin(&mut self, kind: Kind) -> bool {
    if !self.tracked {
      return false;
    }
    let marker =
      if self.markers && kind != Kind::Root { self.push(Op::Concat { len: 0 }) } else { NONE };
    self.frames.push(Frame {
      kind,
      count: 0,
      last: NONE,
      last_line: false,
      last_hard: false,
      previous_hard: false,
      last_ends_with_two: false,
      marker,
    });
    true
  }

  /// Ends the frame that `begin` started.
  #[inline(always)]
  fn end(&mut self, begun: bool) -> Option<Frame> {
    if !begun {
      return None;
    }
    self.end_frame()
  }

  fn end_frame(&mut self) -> Option<Frame> {
    let depth = self.frames.len() as u32;
    let frame = self.frames.pop().unwrap();
    if !self.scans.is_empty() {
      // A concat of one hard line is that hard line, in the list around it.
      let collapses = frame.kind == Kind::Concat && frame.count == 1 && frame.last_hard;
      let mut x = self.scans.len();
      while x > 0 {
        x -= 1;
        if self.scans[x].depth < depth {
          continue;
        }
        if collapses && self.scans[x].depth == depth {
          self.scans[x].depth = depth - 1;
        } else {
          self.scans.remove(x);
        }
      }
      self.update();
    }
    if frame.marker != NONE {
      self.run = false;
      self.ops[frame.marker as usize] = match (frame.count, frame.kind) {
        (0, Kind::Concat | Kind::Contents) => Op::Null,
        (1, Kind::Concat | Kind::Contents) => Op::Hidden,
        _ => Op::Concat { len: self.ops.len() as u32 - frame.marker },
      };
    }
    // A line alone in a container isn't an item of a concat.
    if frame.count == 1
      && frame.last_line
      && frame.kind == Kind::Contents
      && let Op::Line(_, item) = &mut self.ops[frame.last as usize]
    {
      *item = false;
    }
    Some(frame)
  }

  /// Notes the doc that a frame was, or the container at `at`, as the last doc of the frame around it.
  fn after(&mut self, frame: Option<Frame>, at: u32) {
    let Some(top) = self.frames.last_mut() else { return };
    top.count += 1;
    top.previous_hard = top.last_hard;
    match frame {
      Some(frame) if frame.count == 1 && matches!(frame.kind, Kind::Concat | Kind::Root) => {
        top.last = frame.last;
        top.last_line = frame.last_line;
        top.last_hard = frame.last_hard;
        top.last_ends_with_two = frame.last_ends_with_two;
      }
      Some(frame) if matches!(frame.kind, Kind::Concat | Kind::Kept) => {
        top.last = NONE;
        top.last_line = false;
        top.last_hard = false;
        top.last_ends_with_two = frame.count > 1 && frame.last_hard && frame.previous_hard;
      }
      _ => {
        top.last = at;
        top.last_line = false;
        top.last_hard = false;
        top.last_ends_with_two = false;
      }
    }
  }

  /// Whether the last doc of the frame is a concat that ends with two hard lines.
  pub(crate) fn last_ends_with_two_hard_lines(&self) -> bool {
    self.frames.last().is_some_and(|it| it.last_ends_with_two)
  }

  // ───── leaves ─────

  /// `Doc.Text`: joins the run before it. A standalone `" "` at the start of a run stays alone, because
  /// `Printer::process_run` skips a leading `" "` when `new_line_next_string_value && skip_next_new_line`.
  #[inline(always)]
  pub(crate) fn text(&mut self, text: &str) {
    if self.tracked {
      return self.tracked_text(text);
    }
    if text.is_empty() {
      // Next to a text, it changes nothing.
      if !self.run {
        self.push(Op::Empty);
      }
      return;
    }
    self.run_text(text);
  }

  #[inline(always)]
  fn run_text(&mut self, text: &str) {
    let bytes = text.as_bytes();
    let len = bytes.len() as u32;
    let width = if self.ascii { len } else { width(text) as u32 };
    let start = self.buf.len() as u32;
    self.buf.push_str(text);
    let make = |run| {
      if matches!(bytes.last(), Some(b' ' | b'\t')) { Op::Padded(run) } else { Op::Text(run) }
    };
    if self.run {
      let op = self.ops.last_mut().unwrap();
      let (Op::Text(run) | Op::Padded(run)) = *op else { unreachable!() };
      *op = make(Run { start: run.start, len: run.len + len, width: run.width + width });
    } else {
      self.push(make(Run { start, len, width }));
      self.run = bytes != b" " && !self.markers;
    }
  }

  fn tracked_text(&mut self, text: &str) {
    if !self.scans.is_empty() {
      self.scan_leaf(false);
    }
    if text.is_empty() {
      if !self.run || self.markers {
        self.push(Op::Empty);
      }
    } else {
      self.run_text(text);
    }
    let at = self.ops.len() as u32 - 1;
    self.note(at, false, false);
  }

  /// `Doc.Null`: only the serializer and a scan see it.
  #[inline]
  pub(crate) fn null(&mut self) {
    if self.tracked {
      if !self.scans.is_empty() {
        self.scan_leaf(false);
      }
      let at = if self.markers { self.push(Op::Null) } else { NONE };
      self.note(at, false, false);
    }
  }

  #[inline]
  pub(crate) fn line(&mut self, line: Line) {
    if self.tracked {
      return self.tracked_line(line);
    }
    self.effects += 1;
    self.push(Op::Line(line, false));
  }

  fn tracked_line(&mut self, line: Line) {
    let hard = line.is_hard_line();
    if !self.scans.is_empty() && self.scan_leaf(hard) {
      // Removed: `Doc.Null` in its place.
      let at = if self.markers { self.push(Op::Null) } else { NONE };
      self.note(at, false, false);
      return;
    }
    self.effects += 1;
    let at = self.push(Op::Line(line, self.force_flat > 0));
    self.note(at, true, hard);
  }

  /// A leaf op that isn't a text or a line.
  #[inline]
  fn leaf(&mut self, op: Op) {
    if self.tracked {
      if !self.scans.is_empty() {
        self.scan_leaf(false);
      }
      let at = self.push(op);
      self.note(at, false, false);
    } else {
      self.push(op);
    }
  }

  pub(crate) fn break_parent(&mut self) {
    self.leaf(Op::BreakParent);
  }

  pub(crate) fn trim(&mut self) {
    self.leaf(Op::Trim);
  }

  pub(crate) fn directive(&mut self, text: &str) {
    let span = self.span(text);
    self.leaf(Op::Directive(span));
  }

  pub(crate) fn leading_comment(&mut self, text: &str, kind: CommentType) {
    self.effects += 1;
    let span = self.span(text);
    self.leaf(Op::LeadingComment(span, kind));
  }

  pub(crate) fn trailing_comment(&mut self, text: &str, kind: CommentType) {
    self.effects += 1;
    let span = self.span(text);
    self.leaf(Op::TrailingComment(span, kind));
  }

  pub(crate) fn region(&mut self, text: &str, is_end: bool) {
    let span = self.span(text);
    self.leaf(Op::Region(span, is_end));
  }

  /// Writes a leaf doc, or calls a piece.
  #[inline]
  pub(crate) fn emit(&mut self, doc: Doc<'_>) {
    match doc {
      Doc::Null => self.null(),
      Doc::Text(text) => self.text(text),
      Doc::Directive(text) => self.directive(text),
      Doc::Line(line) => self.line(line),
      Doc::BreakParent => self.break_parent(),
      Doc::Trim => self.trim(),
      Doc::LeadingComment(text, kind) => self.leading_comment(text, kind),
      Doc::TrailingComment(text, kind) => self.trailing_comment(text, kind),
      Doc::Region(text, is_end) => self.region(text, is_end),
      Doc::Piece(piece) => self.call(piece),
    }
  }

  /// The piece again, here.
  pub(crate) fn call(&mut self, piece: Piece) {
    if piece.effects {
      self.effects += 1;
    }
    if self.tracked {
      #[cfg(tidy_bench)]
      if self.scans.iter().any(|it| it.depth == self.frames.len() as u32) {
        self.missed += 1;
      }
      if !self.scans.is_empty() {
        self.scan_leaf(false);
      }
      let at = self.push(Op::Call { at: piece.at, len: piece.len });
      self.note(at, false, false);
    } else {
      self.push(Op::Call { at: piece.at, len: piece.len });
    }
  }

  // ───── containers ─────

  /// Opens a frame for a concat: `close_concat` closes it.
  #[inline]
  pub(crate) fn open_concat(&mut self, kind: Kind) -> bool {
    if !self.tracked {
      return false;
    }
    if !self.scans.is_empty() {
      self.scan_open(true);
    }
    self.begin(kind)
  }

  #[inline]
  pub(crate) fn close_concat(&mut self, begun: bool) {
    if begun {
      let frame = self.end(true);
      self.after(frame, NONE);
    }
  }

  /// Starts a `RemoveInitialDoubleHardLine` of the doc written until `end_scan`, or of the list of docs if `list`.
  pub(crate) fn begin_scan(&mut self, list: bool) -> bool {
    self.scans.push(Scan { depth: self.frames.len() as u32 + 1, remove_next: false, root: !list });
    self.tracked = true;
    self.begin(if list { Kind::Concat } else { Kind::Root })
  }

  pub(crate) fn end_scan(&mut self, begun: bool) {
    let frame = self.end(begun);
    self.after(frame, NONE);
  }

  /// Opens a container: what `close_container` takes.
  #[inline(always)]
  fn open_container(&mut self, op: Op, into: bool) -> (u32, bool) {
    if self.tracked {
      return self.open_tracked_container(op, into);
    }
    (self.push(op), false)
  }

  fn open_tracked_container(&mut self, op: Op, into: bool) -> (u32, bool) {
    if !self.scans.is_empty() {
      self.scan_open(into);
    }
    let at = self.push(op);
    (at, self.begin(Kind::Contents))
  }

  #[inline(always)]
  fn close_container(&mut self, (at, begun): (u32, bool)) {
    if self.tracked || begun {
      return self.close_tracked_container(at, begun);
    }
    self.close(at);
  }

  fn close_tracked_container(&mut self, at: u32, begun: bool) {
    self.end(begun);
    self.close(at);
    self.after(None, at);
  }

  /// Ends the container at `at`.
  #[inline(always)]
  fn close(&mut self, at: u32) {
    let len = self.ops.len() as u32 - at;
    self.ops[at as usize].set_len(len);
    self.run = false;
  }

  /// Opens a group: `close_group` closes it.
  #[inline]
  pub(crate) fn open_group(&mut self, id: GroupId) -> (u32, bool, u32) {
    let id = self.id(id);
    if id != NONE {
      self.effects += 1;
    }
    let effects = self.effects;
    let (at, begun) =
      self.open_container(Op::Group { len: 0, id, broken: false, visited: false }, true);
    (at, begun, effects)
  }

  /// Closes the group that `open_group` opened: a group with nothing a mode changes is `Plain`.
  #[inline]
  pub(crate) fn close_group(&mut self, (at, begun, effects): (u32, bool, u32)) {
    self.close_container((at, begun));
    if self.effects == effects
      && let Op::Group { id: NONE, len, .. } = self.ops[at as usize]
    {
      self.ops[at as usize] = Op::Plain { len, broken: false, visited: false };
    }
  }

  pub(crate) fn open_indent(&mut self) -> (u32, bool) {
    self.open_container(Op::Indent { len: 0 }, true)
  }

  pub(crate) fn close_indent(&mut self, open: (u32, bool)) {
    self.close_container(open);
  }

  pub(crate) fn open_always_fits(&mut self) -> (u32, bool) {
    self.open_container(Op::AlwaysFits { len: 0 }, false)
  }

  pub(crate) fn close_always_fits(&mut self, open: (u32, bool)) {
    self.close_container(open);
  }

  pub(crate) fn open_indent_if_break(&mut self, id: GroupId) -> (u32, bool) {
    let id = self.id(id);
    self.effects += 1;
    self.open_container(Op::IndentIfBreak { len: 0, id }, false)
  }

  pub(crate) fn close_indent_if_break(&mut self, open: (u32, bool)) {
    self.close_container(open);
  }

  pub(crate) fn open_force_flat(&mut self) -> (u32, bool) {
    if self.tracked && !self.scans.is_empty() {
      self.scan_open(false);
    }
    self.force_flat += 1;
    self.tracked = true;
    let at = self.push(Op::ForceFlat { len: 0 });
    (at, self.begin(Kind::Contents))
  }

  pub(crate) fn close_force_flat(&mut self, (at, begun): (u32, bool)) {
    let frame = self.end(begun);
    self.close(at);
    self.force_flat -= 1;
    self.update();
    self.after(frame, at);
  }

  /// Opens an `IfBreak`, and its break contents: `flat` starts its flat contents, and `close_if_break` closes it.
  pub(crate) fn open_if_break(&mut self, id: GroupId) -> (u32, bool) {
    let id = self.id(id);
    self.effects += 1;
    self.open_container(Op::IfBreak { len: 0, flat: 0, id }, false)
  }

  /// Ends the break contents of the `IfBreak` that `open` opened, and starts its flat contents.
  pub(crate) fn flat(&mut self, (at, begun): (u32, bool)) -> (u32, bool) {
    self.end(begun);
    let offset = self.ops.len() as u32 - at;
    if let Op::IfBreak { flat, .. } = &mut self.ops[at as usize] {
      *flat = offset;
    }
    self.run = false;
    (at, self.begin(Kind::Contents))
  }

  pub(crate) fn close_if_break(&mut self, open: (u32, bool)) {
    self.close_container(open);
  }

  /// Opens a conditional group, whose options are parts.
  pub(crate) fn open_conditional(&mut self) -> u32 {
    if self.tracked && !self.scans.is_empty() {
      self.scan_open(false);
    }
    self.effects += 1;
    self.push(Op::Conditional { len: 0, broken: false, visited: false })
  }

  pub(crate) fn close_conditional(&mut self, at: u32) {
    self.close(at);
    if self.tracked {
      self.after(None, at);
    }
  }

  pub(crate) fn open_part(&mut self) -> (u32, bool) {
    let at = self.push(Op::Part { len: 0 });
    (at, self.begin(Kind::Contents))
  }

  pub(crate) fn close_part(&mut self, (at, begun): (u32, bool)) {
    self.end(begun);
    self.close(at);
  }

  /// Opens a piece, written to the side: `close_piece` closes it.
  pub(crate) fn open_piece(&mut self) -> (u32, bool, u32) {
    let at = self.push(Op::Detached { len: 0 });
    (at, self.begin(Kind::Concat), self.effects)
  }

  pub(crate) fn close_piece(&mut self, (at, begun, effects): (u32, bool, u32)) -> Piece {
    self.end(begun);
    self.close(at);
    let len = self.ops[at as usize].len();
    Piece { at: at + 1, len: len - 1, effects: self.effects != effects }
  }

  /// Where the next doc starts, and the effects so far, for `part_of`: a text doesn't join a run before it.
  pub(crate) fn mark(&mut self) -> (u32, u32) {
    self.run = false;
    (self.ops.len() as u32, self.effects)
  }

  /// The doc written between two marks, as a piece to call.
  pub(crate) fn part_of(
    &self,
    (start, effects): (u32, u32),
    (end, end_effects): (u32, u32),
  ) -> Piece {
    Piece { at: start, len: end - start, effects: effects != end_effects }
  }

  /// Opens a piece written in a `ForceFlat`: `close_flat_piece` closes it.
  pub(crate) fn open_flat_piece(&mut self) -> (u32, bool, u32) {
    self.force_flat += 1;
    self.tracked = true;
    self.open_piece()
  }

  pub(crate) fn close_flat_piece(&mut self, open: (u32, bool, u32)) -> Piece {
    let piece = self.close_piece(open);
    self.force_flat -= 1;
    self.update();
    piece
  }

  /// `DocUtilities.ContainsBreak` of a piece, before `PropagateBreaks`.
  pub(crate) fn contains_break(&self, piece: Piece) -> bool {
    let mut stack: smallvec::SmallVec<[(u32, u32); 16]> = smallvec::smallvec![];
    let (mut at, mut end) = (piece.at, piece.at + piece.len);
    loop {
      if at >= end {
        match stack.pop() {
          Some(range) => (at, end) = range,
          None => return false,
        }
        continue;
      }
      let op = self.ops[at as usize];
      match op {
        Op::Line(line, _) if line.is_hard() => return true,
        Op::BreakParent => return true,
        // Only the flat contents of an `IfBreak`, and only the contents of a conditional group.
        Op::IfBreak { flat, len, .. } => {
          stack.push((at + len, end));
          (at, end) = (at + flat, at + len);
        }
        Op::Conditional { len, .. } => {
          stack.push((at + len, end));
          (at, end) = self.contents(at + 1);
        }
        Op::AlwaysFits { len } | Op::Detached { len } => at += len,
        Op::Call { at: target, len } => {
          stack.push((at + 1, end));
          (at, end) = (target, target + len);
        }
        _ => at += 1,
      }
    }
  }

  /// Past the markers of the serializer at `at`: where a doc's op is.
  fn unmarked(&self, mut at: u32) -> u32 {
    while let Some(Op::Hidden) = self.ops.get(at as usize) {
      at += 1;
    }
    at
  }

  /// The group that a piece is, if it is one, but not a conditional group.
  fn piece_group(&self, doc: Doc<'_>) -> Option<u32> {
    let Doc::Piece(piece) = doc else { return None };
    if piece.len == 0 {
      return None;
    }
    let at = self.unmarked(piece.at);
    matches!(self.ops[at as usize], Op::Group { .. } | Op::Plain { .. }).then_some(at)
  }

  /// Whether a piece is a group whose contents are an indent.
  pub(crate) fn is_group_of_indent(&self, doc: Doc<'_>) -> bool {
    let Some(group) = self.piece_group(doc) else { return false };
    let (start, end) = self.contents(group);
    let at = self.unmarked(start);
    matches!(self.ops[at as usize], Op::Indent { len } if at + len == end)
  }

  /// Whether a piece is a group of a concat with an indent that `contains_break`.
  pub(crate) fn indent_in_group_contains_break(&self, doc: Doc<'_>) -> bool {
    let Some(group) = self.piece_group(doc) else { return false };
    let (mut at, end) = self.contents(group);
    if let Op::Concat { .. } = self.ops[at as usize] {
      at += 1;
    }
    while at < end {
      let op = self.ops[at as usize];
      if let Op::Indent { len } = op
        && self.contains_break(Piece { at, len, effects: true })
      {
        return true;
      }
      at += op.len();
    }
    false
  }

  /// The contents of the container at `at`.
  fn contents(&self, at: u32) -> (u32, u32) {
    (at + 1, at + self.ops[at as usize].len())
  }

  /// The parts of the conditional group at `at`, in order.
  fn parts(&self, at: u32) -> impl Iterator<Item = u32> + '_ {
    let end = at + self.ops[at as usize].len();
    let mut part = at + 1;
    std::iter::from_fn(move || {
      (part < end).then(|| {
        let this = part;
        part += self.ops[part as usize].len();
        this
      })
    })
  }

  /// `PropagateBreaks.RunOn`: breaks the groups around hard lines, and turns the lines of concats in a `ForceFlat`
  /// into texts. It walks the doc as CSharpier does: calls where they are, the options of a conditional group last
  /// first, and each group once. Contents follow their container, so the walk goes on into them, and a frame says
  /// what to do where one ends.
  fn propagate(&mut self, frames: &mut Vec<Task>, groups: &mut Vec<u32>) {
    let mut force_flat = 0u32;
    let mut can_skip_break = false;
    let mut string_count = 0u32;
    let mut string_count_at_last_hard_line = 0u32;
    groups.clear();
    frames.clear();
    let total = self.ops.len() as u32;
    let mut at = 0u32;
    let mut end = NONE;
    loop {
      while at == end {
        let frame = frames.pop().unwrap();
        match frame.exit {
          Exit::Group(group) => {
            can_skip_break = false;
            groups.pop();
            if broken(&self.ops, group) {
              break_parent(&mut self.ops, groups);
            }
          }
          Exit::ForceFlat => force_flat -= 1,
          Exit::Jump => {}
        }
        at = frame.next;
        end = frames.last().map_or(NONE, |it| it.end);
      }
      if at >= total {
        break;
      }
      let op = self.ops[at as usize];
      match op {
        Op::Text(_) | Op::Padded(_) => {
          can_skip_break = false;
          string_count += 1;
          at += 1;
        }
        Op::Empty => {
          can_skip_break = false;
          at += 1;
        }
        Op::Line(line, item) if force_flat > 0 && item && line != Line::Literal => {
          can_skip_break = false;
          self.ops[at as usize] = if line == Line::Soft {
            Op::Empty
          } else {
            string_count += 1;
            let start = self.buf.len() as u32;
            self.buf.push(' ');
            Op::Text(Run { start, len: 1, width: 1 })
          };
          at += 1;
        }
        Op::Line(line, _) => {
          if line.is_hard() && (force_flat == 0 || line == Line::Literal) {
            let at_start = string_count == string_count_at_last_hard_line;
            if line.is_for_trivia() && (at_start || can_skip_break) {
              if !at_start && groups.len() > 1 {
                set_broken(&mut self.ops, groups[groups.len() - 2]);
              }
            } else {
              break_parent(&mut self.ops, groups);
            }
            if line.is_hard_line() {
              string_count_at_last_hard_line = string_count;
            }
          }
          at += 1;
        }
        Op::BreakParent => {
          if force_flat == 0 {
            break_parent(&mut self.ops, groups);
          }
          at += 1;
        }
        Op::Group { len, visited, broken, .. }
        | Op::Plain { len, visited, broken }
        | Op::Conditional { len, visited, broken } => {
          if visited {
            can_skip_break = false;
            if broken {
              break_parent(&mut self.ops, groups);
            }
            at += len;
            continue;
          }
          match &mut self.ops[at as usize] {
            Op::Group { visited, .. }
            | Op::Plain { visited, .. }
            | Op::Conditional { visited, .. } => *visited = true,
            _ => unreachable!(),
          }
          can_skip_break = true;
          groups.push(at);
          if let Op::Conditional { .. } = op {
            // The last option first, as in CSharpier: each part jumps to the one before it, and the first exits.
            let mut next = at + len;
            let mut exit = Exit::Group(at);
            let mut first = NONE;
            for part in self.parts(at) {
              let (start, part_end) = self.contents(part);
              frames.push(Task { end: part_end, next, exit });
              next = start;
              exit = Exit::Jump;
              first = start;
            }
            at = if first == NONE { at + len } else { first };
            if first == NONE {
              // No options: exits right away.
              frames.push(Task { end: at, next: at, exit: Exit::Group(at - len) });
            }
          } else {
            frames.push(Task { end: at + len, next: at + len, exit: Exit::Group(at) });
            at += 1;
          }
          end = frames.last().unwrap().end;
        }
        Op::IndentIfBreak { len, .. } => {
          // Its break contents are its contents, indented: they are walked twice.
          frames.push(Task { end: at + len, next: at + 1, exit: Exit::Jump });
          end = at + len;
          at += 1;
        }
        Op::ForceFlat { len } => {
          force_flat += 1;
          frames.push(Task { end: at + len, next: at + len, exit: Exit::ForceFlat });
          end = at + len;
          at += 1;
        }
        // `PropagateBreaks` doesn't look inside.
        Op::AlwaysFits { len } | Op::Detached { len } => at += len,
        Op::Call { at: target, len } => {
          frames.push(Task { end: target + len, next: at + 1, exit: Exit::Jump });
          end = target + len;
          at = target;
        }
        Op::Part { .. }
        | Op::Indent { .. }
        | Op::IfBreak { .. }
        | Op::Concat { .. }
        | Op::Directive(_)
        | Op::Trim
        | Op::LeadingComment(..)
        | Op::TrailingComment(..)
        | Op::Region(..)
        | Op::Null
        | Op::Hidden => at += 1,
      }
    }
  }
}

/// Where `Stream::propagate` is in a container or a call: at `end`, it does `exit` and goes on at `next`.
#[derive(Clone, Copy)]
struct Task {
  end: u32,
  next: u32,
  exit: Exit,
}

#[derive(Clone, Copy)]
enum Exit {
  Group(u32),
  ForceFlat,
  Jump,
}
fn broken(ops: &[Op], at: u32) -> bool {
  match ops[at as usize] {
    Op::Group { broken, .. } | Op::Plain { broken, .. } | Op::Conditional { broken, .. } => broken,
    _ => unreachable!(),
  }
}

fn set_broken(ops: &mut [Op], at: u32) {
  match &mut ops[at as usize] {
    Op::Group { broken, .. } | Op::Plain { broken, .. } | Op::Conditional { broken, .. } => {
      *broken = true
    }
    _ => unreachable!(),
  }
}

/// `BreakParentGroup`: breaks the innermost group, unless that's a conditional group.
#[inline]
fn break_parent(ops: &mut [Op], groups: &[u32]) {
  if let Some(&at) = groups.last() {
    match &mut ops[at as usize] {
      Op::Group { broken, .. } | Op::Plain { broken, .. } => *broken = true,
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
  stream: Stream,
  tasks: Vec<Task>,
  groups: Vec<u32>,
  remaining: Vec<Command>,
  scratch: Vec<Command>,
  group_modes: Vec<Option<Mode>>,
  indents: Option<Indents>,
  region_indents: Vec<u32>,
}

thread_local! {
  static BUFFERS: Cell<Buffers> = Cell::new(Buffers::default());
}

/// A stream to write a doc in, with the buffers of the last. `ascii` if all its texts are, which saves measuring them.
pub(crate) fn stream(ascii: bool) -> Stream {
  let mut buffers = BUFFERS.take();
  let mut stream = std::mem::take(&mut buffers.stream);
  BUFFERS.set(buffers);
  stream.clear(ascii, false);
  stream
}

/// `DocPrinter.Print`: propagates breaks in the doc of `stream`, then prints it.
pub(crate) fn print(stream: Stream, options: &PrintOptions<'_>, output: &mut String) {
  let mut buffers = BUFFERS.take();
  buffers.stream = stream;
  print_stream(&mut buffers, options, output);
  BUFFERS.set(buffers);
}
/// Propagates breaks in the stream of `buffers`, then prints it.
fn print_stream(buffers: &mut Buffers, options: &PrintOptions<'_>, output: &mut String) {
  #[cfg(tidy_bench)]
  let start = std::time::Instant::now();
  buffers.stream.propagate(&mut buffers.tasks, &mut buffers.groups);
  #[cfg(tidy_bench)]
  super::profile::lap(2, start);
  #[cfg(tidy_bench)]
  for op in &buffers.stream.ops {
    use super::profile::count;
    count(0, 1);
    match op {
      Op::Text(_) | Op::Padded(_) => count(1, 1),
      Op::Line(..) => count(2, 1),
      Op::Group { .. } | Op::Conditional { .. } => count(3, 1),
      Op::Plain { .. } => count(4, 1),
      Op::Indent { .. } => count(5, 1),
      Op::IfBreak { .. } | Op::IndentIfBreak { .. } => count(6, 1),
      Op::Call { .. } => count(7, 1),
      _ => {}
    }
  }
  #[cfg(tidy_bench)]
  let start = std::time::Instant::now();
  let stream = &buffers.stream;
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
  remaining.push(Command { start: 0, end: stream.ops.len() as u32, indent: 0, mode: Mode::Break });
  let mut group_modes = std::mem::take(&mut buffers.group_modes);
  group_modes.clear();
  group_modes.resize(stream.id_count as usize, None);
  buffers.region_indents.clear();
  let mut printer = Printer {
    code: stream,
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
  #[cfg(tidy_bench)]
  super::profile::lap(3, start);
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
}

struct Printer<'o, 'e> {
  code: &'o Stream,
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

impl Printer<'_, '_> {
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

  /// The mode of the group `id` for an `IfBreak`, or `mode` if there's none. CSharpier throws when an `IfBreak`
  /// comes before the group it targets; this can't.
  fn group_mode(&self, id: u32, mode: Mode) -> Mode {
    match id {
      NONE => mode,
      id => self.group_modes[id as usize].unwrap_or(mode),
    }
  }

  /// Prints the ops of `command` up to the first container, which pushes the rest.
  fn process(&mut self, command: Command) {
    let Command { mut start, end, indent, mode } = command;
    let code = self.code;
    let ops = code.ops.as_slice();
    while start < end {
      let at = start;
      let op = ops[at as usize];
      match op {
        Op::Text(run) | Op::Padded(run) => {
          start += 1;
          self.process_run(run, indent);
        }
        Op::Line(line, _) => {
          start += 1;
          self.process_line(line, mode, indent);
        }
        Op::Plain { .. } => {
          start += 1;
          self.should_remeasure = false;
        }
        Op::Group { id: NONE, broken: false, .. }
          if matches!(mode, Mode::Flat | Mode::ForceFlat) && !self.should_remeasure =>
        {
          start += 1;
        }
        Op::AlwaysFits { .. }
        | Op::Part { .. }
        | Op::Concat { .. }
        | Op::Empty
        | Op::BreakParent
        | Op::Null
        | Op::Hidden => {
          start += 1;
        }
        Op::Detached { len } => start += len,
        Op::Directive(text) => {
          start += 1;
          self.process_string(code.text_of(text), indent);
        }
        Op::Trim => {
          start += 1;
          self.current_width -= trim_trailing_whitespace(self.output) as isize;
          self.new_line_next_string_value = false;
        }
        Op::LeadingComment(comment, kind) => {
          start += 1;
          trim_trailing_whitespace(self.output);
          if (!self.output.is_empty() && !self.output.ends_with('\n'))
            || self.new_line_next_string_value
          {
            self.output.push_str(self.options.end_of_line);
          }
          self.append_comment(code.text_of(comment), kind, indent);
          self.current_width = self.indent_length(indent) as isize;
          self.new_line_next_string_value = false;
          self.skip_next_new_line = false;
        }
        Op::TrailingComment(comment, _) => {
          start += 1;
          trim_trailing_whitespace(self.output);
          self.output.push(' ');
          self.output.push_str(code.text_of(comment));
          self.current_width = self.indent_length(indent) as isize;
          if mode != Mode::ForceFlat {
            self.new_line_next_string_value = true;
            self.skip_next_new_line = true;
          }
        }
        Op::Region(text, is_end) => {
          start += 1;
          let at = if is_end { self.region_indents.pop().unwrap_or(indent) } else { indent };
          self.output.push_str(&self.indents.list[at as usize].value);
          if !is_end {
            self.region_indents.push(indent);
          }
          self.output.push_str(code.text_of(text));
        }
        Op::Group { len, .. } | Op::Conditional { len, .. } => {
          start += len;
          self.push((start, end), mode, indent);
          self.process_group(at, op, mode, indent);
          return;
        }
        Op::Indent { len } => {
          start += len;
          self.push((start, end), mode, indent);
          let indent = self.indents.increase(indent);
          self.push((at + 1, at + len), mode, indent);
          return;
        }
        Op::IfBreak { len, flat, id } => {
          start += len;
          self.push((start, end), mode, indent);
          let contents = if self.group_mode(id, mode) == Mode::Break {
            (at + 1, at + flat)
          } else {
            (at + flat, at + len)
          };
          self.push(contents, mode, indent);
          return;
        }
        Op::IndentIfBreak { len, id } => {
          start += len;
          self.push((start, end), mode, indent);
          let indent = if self.group_mode(id, mode) == Mode::Break {
            self.indents.increase(indent)
          } else {
            indent
          };
          self.push((at + 1, at + len), mode, indent);
          return;
        }
        Op::ForceFlat { len } => {
          start += len;
          self.push((start, end), mode, indent);
          self.push((at + 1, at + len), Mode::ForceFlat, indent);
          return;
        }
        Op::Call { at: target, len } => {
          start += 1;
          self.push((start, end), mode, indent);
          self.push((target, target + len), mode, indent);
          return;
        }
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
    let text = &self.code.buf[run.start as usize..(run.start + run.len) as usize];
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
      Op::Conditional { broken, .. } => (code.contents(at + 1), broken, NONE),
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
      } else if let Op::Conditional { .. } = op {
        if broken {
          let last = code.parts(at).last().unwrap();
          self.push(code.contents(last), Mode::Break, indent);
        } else {
          let mut found = false;
          for part in code.parts(at).skip(1) {
            let (start, end) = code.contents(part);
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
      let at = cur.start;
      let op = ops[at as usize];
      match op {
        Op::Plain { .. }
        | Op::Indent { .. }
        | Op::IndentIfBreak { .. }
        | Op::Part { .. }
        | Op::Concat { .. }
        | Op::Empty
        | Op::BreakParent
        | Op::Null
        | Op::Hidden
        | Op::Group { id: NONE, broken: false, .. } => {
          cur.start = at + 1;
          continue;
        }
        Op::ForceFlat { .. } if cur.mode == Mode::ForceFlat => {
          cur.start = at + 1;
          continue;
        }
        Op::AlwaysFits { len } | Op::Detached { len } => {
          cur.start = at + len;
          continue;
        }
        Op::Text(run) | Op::Padded(run) => {
          if remaining_width < 0 || return_false_if_more_strings_found {
            break false;
          }
          cur.start = at + 1;
          output_length += run.len as isize;
          trailing_whitespace = if matches!(op, Op::Padded(_)) {
            let bytes = &code.buf.as_bytes()[run.start as usize..(run.start + run.len) as usize];
            let count = bytes.iter().rev().take_while(|&&b| matches!(b, b' ' | b'\t')).count();
            if count == bytes.len() { trailing_whitespace + count as isize } else { count as isize }
          } else {
            0
          };
          remaining_width -= run.width as isize;
          continue;
        }
        _ => {}
      }
      if remaining_width < 0 {
        break false;
      }
      cur.start = at + op.len();
      let mode = cur.mode;
      match op {
        Op::Directive(_) => {}
        Op::Line(line, _) => {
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
        Op::Group { len, id, broken, .. } => {
          let group_mode = if broken { Mode::Break } else { mode };
          if id != NONE {
            self.group_modes[id as usize] = Some(group_mode);
          }
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start: at + 1, end: at + len, indent: 0, mode: group_mode };
        }
        Op::Conditional { broken, .. } => {
          let group_mode = if broken { Mode::Break } else { mode };
          let part = match group_mode {
            Mode::Break => code.parts(at).last().unwrap(),
            _ => at + 1,
          };
          let (start, end) = code.contents(part);
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start, end, indent: 0, mode: group_mode };
        }
        Op::IfBreak { len, flat, id } => {
          let (start, end) = if self.group_mode(id, mode) == Mode::Break {
            (at + 1, at + flat)
          } else {
            (at + flat, at + len)
          };
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start, end, indent: 0, mode };
        }
        Op::Call { at: target, len } => {
          if cur.start < cur.end {
            scratch.push(cur);
          }
          cur = Command { start: target, end: target + len, indent: 0, mode };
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
        _ => unreachable!(),
      }
    };
    self.scratch = scratch;
    result
  }
}

// ───────────────────────────── DocSerializer ─────────────────────────────

/// `DocSerializer.Serialize`, after `PropagateBreaks` has turned the lines in `ForceFlat` into texts: the doc of a
/// stream written with markers, as CSharpier writes it, to compare with the oracle's `doc` command.
#[cfg(tidy_bench)]
pub fn serialize(mut stream: Stream, group_names: &[&str]) -> String {
  stream.propagate(&mut Vec::new(), &mut Vec::new());
  let mut out = String::new();
  let mut at = stream.skip(0);
  while at < stream.ops.len() as u32 {
    at = stream.serialize_item(at, group_names, &mut out, 0, Parent::None);
    at = stream.skip(at);
  }
  out
}

/// A stream for the serializer: each text an op of its own, with concats and nulls.
#[cfg(tidy_bench)]
pub(crate) fn marked_stream() -> Stream {
  let mut stream = Stream::default();
  stream.clear(false, true);
  stream
}
/// The doc around an item, for the serializer, which writes a concat in a group, an indent or a `ForceFlat` as its
/// items.
#[cfg(tidy_bench)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Parent {
  None,
  Contents,
  Other,
}

#[cfg(tidy_bench)]
impl Stream {
  /// Past the pieces and the concats of one doc at `at`: where the doc is.
  fn skip(&self, mut at: u32) -> u32 {
    while let Some(op) = self.ops.get(at as usize) {
      match op {
        Op::Detached { len } => at += len,
        Op::Hidden => at += 1,
        _ => break,
      }
    }
    at
  }

  /// Writes the item at `at`, and returns where the next is.
  fn serialize_item(
    &self,
    at: u32,
    group_names: &[&str],
    out: &mut String,
    indent: usize,
    parent: Parent,
  ) -> u32 {
    let pad = |out: &mut String, by: usize| out.extend(std::iter::repeat_n(' ', by * 4));
    let group_name = |id: u32| group_names.get(id as usize).copied().unwrap_or("");
    let op = self.ops[at as usize];
    let next = at + op.len();
    // The single item of a container's contents.
    let child = |out: &mut String, at: u32, parent: Parent| {
      self.serialize_item(self.skip(at), group_names, out, indent + 1, parent);
    };
    match op {
      Op::Detached { .. } | Op::Hidden => return next,
      Op::Null => {
        pad(out, indent);
        out.push_str("Doc.Null");
      }
      Op::AlwaysFits { .. } => {
        pad(out, indent);
        out.push_str("Doc.AlwaysFits(\n");
        child(out, at + 1, Parent::Other);
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::Trim => {
        pad(out, indent);
        out.push_str("Doc.Trim");
      }
      Op::Empty => {
        pad(out, indent);
        out.push_str("\"\"");
      }
      Op::Text(run) | Op::Padded(run) => {
        pad(out, indent);
        out.push('"');
        out.push_str(&self.text_of(Span { start: run.start, len: run.len }).replace('"', "\\\""));
        out.push('"');
      }
      Op::Directive(text) => {
        pad(out, indent);
        out.push_str("Doc.Directive(\"");
        out.push_str(&self.text_of(text).replace('"', "\\\""));
        out.push_str("\")");
      }
      Op::Line(line, _) => {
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
      Op::BreakParent => {
        pad(out, indent);
        out.push_str("Doc.BreakParent");
      }
      Op::Conditional { .. } => {
        pad(out, indent);
        out.push_str("Doc.ConditionalGroup(\n");
        let parts: Vec<u32> = self.parts(at).collect();
        for (index, part) in parts.iter().enumerate() {
          child(out, part + 1, Parent::None);
          if index < parts.len() - 1 {
            out.push_str(",\n");
          }
        }
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::Group { .. } | Op::Plain { .. } => {
        let id = if let Op::Group { id, .. } = op { id } else { NONE };
        pad(out, indent);
        out.push_str(if id != NONE { "Doc.GroupWithId(\n" } else { "Doc.Group(\n" });
        if id != NONE {
          pad(out, indent + 1);
          out.push_str(&format!("\"{}\",\n", group_name(id)));
        }
        child(out, at + 1, Parent::Contents);
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::Concat { len } => {
        let skip = parent == Parent::Contents;
        if !skip {
          pad(out, indent);
          out.push_str("Doc.Concat(");
          if len > 1 {
            out.push('\n');
          }
        }
        let mut item = at + 1;
        let mut first = true;
        while item < at + len {
          if matches!(self.ops[item as usize], Op::Detached { .. } | Op::Hidden) {
            item = self.skip(item);
            continue;
          }
          if !first {
            out.push_str(",\n");
          }
          first = false;
          item = self.serialize_item(
            item,
            group_names,
            out,
            if skip { indent } else { indent + 1 },
            Parent::None,
          );
        }
        if !skip {
          out.push('\n');
          pad(out, indent);
          out.push(')');
        }
      }
      Op::Indent { .. } | Op::ForceFlat { .. } => {
        pad(out, indent);
        out.push_str(if matches!(op, Op::Indent { .. }) {
          "Doc.Indent(\n"
        } else {
          "Doc.ForceFlat(\n"
        });
        child(out, at + 1, Parent::Contents);
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::IndentIfBreak { id, .. } => {
        pad(out, indent);
        out.push_str("Doc.IndentIfBreak(\n");
        child(out, at + 1, Parent::Other);
        out.push_str(",\n");
        pad(out, indent + 1);
        out.push_str(&format!("\"{}\"", if id == NONE { "" } else { group_name(id) }));
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::IfBreak { flat, id, .. } => {
        pad(out, indent);
        out.push_str("Doc.IfBreak(\n");
        child(out, at + 1, Parent::Other);
        out.push_str(",\n");
        child(out, at + flat, Parent::Other);
        if id != NONE {
          out.push_str(",\n");
          pad(out, indent + 1);
          out.push_str(&format!("\"{}\"", group_name(id)));
        }
        out.push('\n');
        pad(out, indent);
        out.push(')');
      }
      Op::LeadingComment(comment, kind) => {
        pad(out, indent);
        let comment = self.text_of(comment);
        out.push_str(&format!("Doc.LeadingComment(\"{comment}\", CommentType.{kind:?})"));
      }
      Op::TrailingComment(comment, kind) => {
        pad(out, indent);
        let comment = self.text_of(comment);
        out.push_str(&format!("Doc.TrailingComment(\"{comment}\", CommentType.{kind:?})"));
      }
      Op::Region(text, is_end) => {
        pad(out, indent);
        let text = self.text_of(text);
        out.push_str(&format!(
          "Doc.{}(\"{text}\")",
          if is_end { "EndRegion" } else { "BeginRegion" }
        ));
      }
      Op::Call { at: target, .. } => {
        self.serialize_item(self.skip(target), group_names, out, indent, parent);
      }
      Op::Part { .. } => unreachable!("a part is in a conditional group"),
    }
    next
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn print_doc(write: impl Fn(&mut Stream), width: usize) -> String {
    let mut stream = stream(true);
    write(&mut stream);
    let mut out = String::new();
    let options = PrintOptions {
      width,
      indent_size: 4,
      use_tabs: false,
      end_of_line: "\n",
      trim_initial_lines: true,
    };
    print(stream, &options, &mut out);
    out
  }

  #[test]
  fn groups_break_when_too_wide() {
    let call = |s: &mut Stream| {
      let group = s.open_group(GroupId::NONE);
      s.text("call(");
      let indent = s.open_indent();
      s.line(Line::Soft);
      s.text("first,");
      s.line(Line::Line);
      s.text("second");
      s.close_indent(indent);
      s.line(Line::Soft);
      s.text(")");
      s.close_group(group);
    };
    assert_eq!(print_doc(call, 100), "call(first, second)\n");
    assert_eq!(print_doc(call, 10), "call(\n    first,\n    second\n)\n");
  }

  #[test]
  fn hard_lines_break_groups() {
    let doc = |s: &mut Stream| {
      let group = s.open_group(GroupId::NONE);
      s.text("a");
      s.line(Line::Line);
      s.text("b");
      s.line(Line::Hard);
      s.text("c");
      s.close_group(group);
    };
    assert_eq!(print_doc(doc, 100), "a\nb\nc\n");
  }

  #[test]
  fn trailing_comments_move_the_next_text_down() {
    let doc = |s: &mut Stream| {
      s.text("a");
      s.trailing_comment("// c", CommentType::SingleLine);
      s.text(" ");
      s.text("b");
    };
    assert_eq!(print_doc(doc, 100), "a // c\nb\n");
  }

  #[test]
  fn removes_a_second_hard_line_at_the_start() {
    let doc = |s: &mut Stream| {
      s.text("x");
      let scan = s.begin_scan(false);
      let indent = s.open_indent();
      s.line(Line::Hard);
      let concat = s.open_concat(Kind::Concat);
      s.line(Line::Hard);
      s.text("a");
      s.close_concat(concat);
      s.close_indent(indent);
      s.end_scan(scan);
      s.line(Line::Hard);
      s.text("b");
    };
    assert_eq!(print_doc(doc, 100), "x\n    a\nb\n");
    let kept = |s: &mut Stream| {
      s.text("x");
      let scan = s.begin_scan(false);
      let indent = s.open_indent();
      let concat = s.open_concat(Kind::Concat);
      s.line(Line::Hard);
      s.null();
      s.close_concat(concat);
      s.line(Line::Hard);
      s.text("a");
      s.close_indent(indent);
      s.end_scan(scan);
    };
    assert_eq!(print_doc(kept, 100), "x\n\n    a\n");
  }
}
