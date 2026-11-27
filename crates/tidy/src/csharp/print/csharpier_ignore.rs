//! `CSharpierIgnore`: `// csharpier-ignore` comments, and ranges between `// csharpier-ignore-start` and
//! `// csharpier-ignore-end`, which keep code as it is.

use super::prelude::*;

/// Whether `comment` is `text`, alone or before ` -`: the regex `^<text>($| -)`.
fn is_marker(comment: &str, text: &str) -> bool {
  comment.strip_prefix(text).is_some_and(|rest| rest.is_empty() || rest.starts_with(" -"))
}

/// `IgnoreRegex`: `^// csharpier-ignore($| -)`.
pub(crate) fn is_ignore(comment: &str) -> bool {
  is_marker(comment, "// csharpier-ignore")
}

/// `IgnoreStartRegex`.
pub(crate) fn is_ignore_start(comment: &str) -> bool {
  is_marker(comment, "// csharpier-ignore-start")
}

/// `IgnoreEndRegex`.
pub(crate) fn is_ignore_end(comment: &str) -> bool {
  is_marker(comment, "// csharpier-ignore-end")
}

pub(crate) fn has_ignore_comment(node: Node<'_>) -> bool {
  token::has_leading_comment_matching(node.leading_trivia(), is_ignore)
}

pub(crate) fn has_ignore_comment_token(token: Token<'_>) -> bool {
  token::has_leading_comment_matching(token.leading_trivia(), is_ignore)
}

pub(crate) fn is_node_ignored(node: Node<'_>) -> bool {
  // `BaseMethodDeclaration` and `AttributeList` handle these.
  if nodes::is_base_method_declaration(node.kind())
    && !BaseMethodDeclarationSyntax(node).attribute_lists().is_empty()
  {
    return false;
  }
  node.parent().is_some_and(|it| {
    matches!(
      it.kind(),
      SyntaxKind::ClassDeclaration
        | SyntaxKind::StructDeclaration
        | SyntaxKind::InterfaceDeclaration
        | SyntaxKind::RecordDeclaration
        | SyntaxKind::RecordStructDeclaration
        | SyntaxKind::EnumDeclaration
        | SyntaxKind::Block
        | SyntaxKind::CompilationUnit
        | SyntaxKind::NamespaceDeclaration
        | SyntaxKind::SwitchSection
    )
  }) && has_ignore_comment(node)
}

/// `PrintNodesRespectingRangeIgnore`, and the docs joined by `separator`: `Doc.Concat` of them.
pub(crate) fn print_nodes_respecting_range_ignore<'a, T: Typed<'a> + Into<Node<'a>> + 'a>(
  list: SyntaxList<'a, T>,
  separator: Doc<'a>,
  c: &mut Context<'a>,
) {
  c.concat(|c| {
    let mut count = 0;
    let mut push = |c: &mut Context<'a>| {
      if count != 0 {
        c.emit(separator);
      }
      count += 1;
    };
    let mut unformatted_code: Option<String> = None;
    let mut print_unformatted = false;
    let mut first_unformatted_node: Option<Node<'a>> = None;
    for node in list.iter() {
      let node: Node<'a> = node.into();
      if c.ignores && token::has_leading_comment_matching(node.leading_trivia(), is_ignore_end) {
        let ignored = c.str(dotnet_trim(unformatted_code.as_deref().unwrap_or_default()));
        push(c);
        ignored_code(first_unformatted_node, ignored, c);
        if let Some(code) = &mut unformatted_code {
          code.clear();
        }
        first_unformatted_node = None;
        print_unformatted = false;
      } else if c.ignores
        && token::has_leading_comment_matching(node.leading_trivia(), is_ignore_start)
      {
        first_unformatted_node.get_or_insert(node);
        print_unformatted = true;
      }
      if print_unformatted {
        print_without_formatting(node, c, unformatted_code.get_or_insert_with(String::new));
      } else {
        push(c);
        node::print(node, c);
      }
    }
    if let Some(code) = unformatted_code
      && !code.is_empty()
    {
      let ignored = c.str(dotnet_trim(&code));
      push(c);
      ignored_code(first_unformatted_node, ignored, c);
    }
  })
}

fn ignored_code<'a>(first: Option<Node<'a>>, code: &'a str, c: &mut Context<'a>) {
  match first {
    Some(node) if node.is_statement() => c.concat(|c| {
      c.emit(extra_new_lines::print(node));
      c.text(code);
    }),
    _ => c.text(code),
  }
}
/// `PrintWithoutFormatting` of a node: its text, with the whitespace at the ends of lines trimmed.
pub(crate) fn print_without_formatting(node: Node<'_>, c: &Context<'_>, output: &mut String) {
  replace_line_endings(node.full_text(), c.line_ending, output);
}

/// `WhiteSpaceLineEndingsRegex.Replace(text, lineEnding)`: replaces `[\t\v\f ]*(\r\n?|\n)` with `line_ending`.
pub(crate) fn replace_line_endings(text: &str, line_ending: &str, output: &mut String) {
  let bytes = text.as_bytes();
  let mut copied = 0;
  let mut spaces = 0;
  let mut at = 0;
  while at < bytes.len() {
    match bytes[at] {
      b'\t' | b'\x0B' | b'\x0C' | b' ' => {}
      b'\r' | b'\n' => {
        output.push_str(&text[copied..spaces]);
        output.push_str(line_ending);
        if bytes[at] == b'\r' && bytes.get(at + 1) == Some(&b'\n') {
          at += 1;
        }
        copied = at + 1;
        spaces = at + 1;
        at += 1;
        continue;
      }
      _ => spaces = at + 1,
    }
    at += 1;
  }
  output.push_str(&text[copied..]);
}

/// The trimmed text of a node without formatting, in the arena.
pub(crate) fn print_without_formatting_trimmed<'a>(node: Node<'a>, c: &Context<'a>) -> &'a str {
  let mut code = String::new();
  print_without_formatting(node, c, &mut code);
  c.str(dotnet_trim(&code))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn matches_ignore_comments() {
    assert!(is_ignore("// csharpier-ignore"));
    assert!(is_ignore("// csharpier-ignore - because"));
    assert!(!is_ignore("// csharpier-ignore-start"));
    assert!(!is_ignore("// csharpier-ignored"));
    assert!(!is_ignore("//csharpier-ignore"));
    assert!(!is_ignore(" // csharpier-ignore"));
    assert!(is_ignore_start("// csharpier-ignore-start"));
    assert!(is_ignore_start("// csharpier-ignore-start - for now"));
    assert!(!is_ignore_start("// csharpier-ignore-start-"));
    assert!(is_ignore_end("// csharpier-ignore-end"));
    assert!(!is_ignore_end("// csharpier-ignore-end2"));
  }

  #[test]
  fn trims_whitespace_before_line_endings() {
    let mut out = String::new();
    replace_line_endings("a  \r\nb\t\rc \n d \x0C", "\n", &mut out);
    assert_eq!(out, "a\nb\nc\n d \x0C");
  }
}
