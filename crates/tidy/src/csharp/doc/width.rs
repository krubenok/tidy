//! The widths of texts, as CSharpier measures them.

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
