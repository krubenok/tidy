//! `InterpolatedStringExpression`: `$"a{b}"`, which stays on one line.

use super::super::prelude::*;

use super::super::token::split_lines;

pub(crate) fn print<'a>(node: InterpolatedStringExpressionSyntax<'a>, c: &mut Context<'a>) {
  let previous = std::mem::replace(&mut c.state.in_interpolated_string, true);
  print_contents(node, c);
  c.state.in_interpolated_string = previous;
}

fn print_contents<'a>(node: InterpolatedStringExpressionSyntax<'a>, c: &mut Context<'a>) {
  // Interpolations with lines aren't forced flat: how to indent them is a hard problem, and they are rare.
  if has_multi_line_interpolation(node) {
    let trivia = token::print_leading_trivia_list(node.leading_trivia(), c);
    return c.concat(|c| {
      token::emit_list(&trivia, c);
      c.text(node.text());
    });
  }
  if node.string_start_token().kind() == SyntaxKind::InterpolatedMultiLineRawStringStartToken {
    return raw_string(node, c);
  }
  // CSharpier prints the contents before the leading trivia of the string.
  let contents = c.flat_piece(|c| {
    token::print_without_leading_trivia(node.string_start_token(), c);
    for content in node.contents().iter() {
      node::print(content, c);
    }
    token::print_without_trailing_trivia(node.string_end_token(), c);
  });
  // The trivia is outside, so it isn't forced flat.
  c.concat(|c| {
    let trivia = token::print_leading_trivia(node.string_start_token(), c);
    trivia.emit(c);
    c.force_flat(|c| c.emit(contents));
    token::print_trailing_trivia(node.string_end_token(), c);
  })
}
pub(crate) fn has_multi_line_interpolation(node: InterpolatedStringExpressionSyntax<'_>) -> bool {
  node
    .contents()
    .iter()
    .any(|it| it.kind() == SyntaxKind::Interpolation && it.text().contains('\n'))
}

fn raw_string<'a>(node: InterpolatedStringExpressionSyntax<'a>, c: &mut Context<'a>) {
  let end_text = node.string_end_token().text();
  let end_delimiter_is_indented = end_text
    .chars()
    .find(|it| !matches!(it, '\r' | '\n'))
    .is_some_and(|it| matches!(it, '\t' | ' '));
  let indentation = raw_indentation(end_text);
  c.indent_if(token::should_indent_raw_string(Some(node.0)), |c| {
    c.concat(|c| {
      token::print(node.string_start_token(), c);
      c.emit(if end_delimiter_is_indented { Doc::HARD_LINE_NO_TRIM } else { Doc::LITERAL_LINE });
      let mut at_line_start = true;
      let mut last_is_empty_text = false;
      for content in node.contents().iter() {
        if content.kind() == SyntaxKind::Interpolation {
          interpolation::print(InterpolationSyntax(content), c);
          last_is_empty_text = false;
          at_line_start = false;
        } else if content.kind() == SyntaxKind::InterpolatedStringText {
          let text = InterpolatedStringTextSyntax(content).text_token().text();
          let lines: SmallVec<[&str; 8]> = split_lines(text).collect();
          let mut value = SmallVec::<[&str; 8]>::new();
          for (index, line) in lines.iter().enumerate() {
            let starts_line = index > 0 || at_line_start;
            value.push(if starts_line {
              line.get(indentation..).unwrap_or_default()
            } else {
              line
            });
          }
          at_line_start = false;
          if value.iter().all(|it| it.is_empty()) && value.len() == 1 {
            continue;
          }
          let count = value.len();
          for (index, line) in value.into_iter().enumerate() {
            c.text(line);
            last_is_empty_text = line.is_empty();
            if index == count - 1 {
              continue;
            }
            c.emit(if !end_delimiter_is_indented {
              Doc::LITERAL_LINE
            } else if line.is_empty() {
              Doc::HARD_LINE
            } else {
              Doc::HARD_LINE_NO_TRIM
            });
            last_is_empty_text = false;
          }
        }
      }
      c.emit(if !end_delimiter_is_indented {
        Doc::LITERAL_LINE
      } else if last_is_empty_text {
        Doc::HARD_LINE
      } else {
        Doc::HARD_LINE_NO_TRIM
      });
      token::print(node.string_end_token(), c);
    })
  })
}
/// The whitespace before the closing quotes of a raw string, which its lines leave out.
fn raw_indentation(end_text: &str) -> usize {
  let last = split_lines(end_text).last().unwrap_or_default();
  last.len() - last.trim_start_matches(token::is_raw_whitespace).len()
}
