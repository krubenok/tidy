//! .NET's string functions that CSharpier's printer relies on.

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
