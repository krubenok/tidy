//! `InterpolatedStringExpression`: `$"a{b}"`, which stays on one line.

use super::super::prelude::*;

use super::super::token::split_lines;

pub(crate) fn print<'a>(
  node: InterpolatedStringExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let previous = std::mem::replace(&mut c.state.in_interpolated_string, true);
  let doc = print_contents(node, c);
  c.state.in_interpolated_string = previous;
  doc
}

fn print_contents<'a>(
  node: InterpolatedStringExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  // Interpolations with lines aren't forced flat: how to indent them is a hard problem, and they are rare.
  if has_multi_line_interpolation(node) {
    let trivia = token::print_leading_trivia_list(node.leading_trivia(), c);
    return d.concat([trivia, Doc::Text(node.text())]);
  }
  if node.string_start_token().kind() == SyntaxKind::InterpolatedMultiLineRawStringStartToken {
    return raw_string(node, c);
  }
  let mut docs = d.vec(node.contents().len() + 2);
  docs.push(token::print_without_leading_trivia(node.string_start_token(), c));
  for content in node.contents().iter() {
    docs.push(node::print(content, c));
  }
  docs.push(token::print_without_trailing_trivia(node.string_end_token(), c));
  // The trivia is outside, so it isn't forced flat.
  d.concat([
    token::print_leading_trivia(node.string_start_token(), c),
    d.force_flat(docs),
    token::print_trailing_trivia(node.string_end_token(), c),
  ])
}

pub(crate) fn has_multi_line_interpolation(node: InterpolatedStringExpressionSyntax<'_>) -> bool {
  node
    .contents()
    .iter()
    .any(|it| it.kind() == SyntaxKind::Interpolation && it.text().contains('\n'))
}

fn raw_string<'a>(node: InterpolatedStringExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let end_text = node.string_end_token().text();
  let end_delimiter_is_indented = end_text
    .chars()
    .find(|it| !matches!(it, '\r' | '\n'))
    .is_some_and(|it| matches!(it, '\t' | ' '));
  let indentation = raw_indentation(end_text);
  let mut contents = d.vec(node.contents().len() * 2 + 4);
  contents.push(token::print(node.string_start_token(), c));
  contents.push(if end_delimiter_is_indented { Doc::HARD_LINE_NO_TRIM } else { Doc::LITERAL_LINE });
  let mut at_line_start = true;
  for content in node.contents().iter() {
    if content.kind() == SyntaxKind::Interpolation {
      contents.push(interpolation::print(InterpolationSyntax(content), c));
      at_line_start = false;
    } else if content.kind() == SyntaxKind::InterpolatedStringText {
      let text = InterpolatedStringTextSyntax(content).text_token().text();
      let lines: SmallVec<[&str; 8]> = split_lines(text).collect();
      let mut value = SmallVec::<[&str; 8]>::new();
      for (index, line) in lines.iter().enumerate() {
        let starts_line = index > 0 || at_line_start;
        value.push(if starts_line { line.get(indentation..).unwrap_or_default() } else { line });
      }
      at_line_start = false;
      if value.iter().all(|it| it.is_empty()) && value.len() == 1 {
        continue;
      }
      let count = value.len();
      for (index, line) in value.into_iter().enumerate() {
        contents.push(Doc::Text(line));
        if index == count - 1 {
          continue;
        }
        contents.push(if !end_delimiter_is_indented {
          Doc::LITERAL_LINE
        } else if line.is_empty() {
          Doc::HARD_LINE
        } else {
          Doc::HARD_LINE_NO_TRIM
        });
      }
    }
  }
  contents.push(if !end_delimiter_is_indented {
    Doc::LITERAL_LINE
  } else if contents.last() == Some(&Doc::Text("")) {
    Doc::HARD_LINE
  } else {
    Doc::HARD_LINE_NO_TRIM
  });
  contents.push(token::print(node.string_end_token(), c));
  let contents = d.concat_vec(contents);
  d.indent_if(token::should_indent_raw_string(Some(node.0)), contents)
}

/// The whitespace before the closing quotes of a raw string, which its lines leave out.
fn raw_indentation(end_text: &str) -> usize {
  let last = split_lines(end_text).last().unwrap_or_default();
  last.len() - last.trim_start_matches(token::is_raw_whitespace).len()
}
