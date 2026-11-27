//! `SeparatedSyntaxList`: lists with separators, such as arguments, with what follows each separator.

use super::prelude::*;
use super::syntax_node_extensions::first_comment;

pub(crate) fn print<'a, T: Typed<'a> + Into<Node<'a>> + 'a>(
  list: SeparatedList<'a, T>,
  print_func: impl FnMut(T, &mut Context<'a>) -> Doc<'a>,
  after_separator: Doc<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  print_impl(list, print_func, after_separator, c, 0, None)
}

/// `Print` with a `startingIndex`.
pub(crate) fn print_from<'a, T: Typed<'a> + Into<Node<'a>> + 'a>(
  list: SeparatedList<'a, T>,
  print_func: impl FnMut(T, &mut Context<'a>) -> Doc<'a>,
  after_separator: Doc<'a>,
  c: &mut Context<'a>,
  starting_index: usize,
) -> Doc<'a> {
  print_impl(list, print_func, after_separator, c, starting_index, None)
}

/// `PrintWithTrailingComma`: without a closing token, it adds no trailing comma where there is none.
pub(crate) fn print_with_trailing_comma<'a, T: Typed<'a> + Into<Node<'a>> + 'a>(
  list: SeparatedList<'a, T>,
  print_func: impl FnMut(T, &mut Context<'a>) -> Doc<'a>,
  after_separator: Doc<'a>,
  c: &mut Context<'a>,
  closing_token: Option<Token<'a>>,
) -> Doc<'a> {
  print_impl(list, print_func, after_separator, c, 0, closing_token)
}

fn print_impl<'a, T: Typed<'a> + Into<Node<'a>> + 'a>(
  list: SeparatedList<'a, T>,
  mut print_func: impl FnMut(T, &mut Context<'a>) -> Doc<'a>,
  after_separator: Doc<'a>,
  c: &mut Context<'a>,
  starting_index: usize,
  closing_token: Option<Token<'a>>,
) -> Doc<'a> {
  let d = c.d;
  let count = list.len();
  let separator_count = list.separator_count();
  let mut docs = d.vec(if count <= 3 { 8 } else { count * 3 });
  let mut unformatted_code: Option<String> = None;
  let mut print_unformatted = false;
  for x in starting_index..count {
    let member = list.get(x);
    let member_node: Node<'a> = member.into();
    let leading_trivia = member_node.leading_trivia();
    if c.ignores
      && token::has_leading_comment_matching(leading_trivia, csharpier_ignore::is_ignore_end)
    {
      docs.push(Doc::Text(d.str(dotnet_trim(unformatted_code.as_deref().unwrap_or_default()))));
      if let Some(code) = &mut unformatted_code {
        code.clear();
      }
      print_unformatted = false;
    } else if c.ignores
      && token::has_leading_comment_matching(leading_trivia, csharpier_ignore::is_ignore_start)
    {
      if !print_unformatted && x > 0 {
        docs.push(Doc::HARD_LINE);
      }
      print_unformatted = true;
    }

    if print_unformatted {
      let code = unformatted_code.get_or_insert_with(String::new);
      csharpier_ignore::print_without_formatting(member_node, c, code);
      if x < separator_count {
        code.push_str(dotnet_trim(list.separator(x).full_text()));
        code.push_str(c.line_ending);
      }
      continue;
    }

    let last_has_no_separator = x >= separator_count;
    let mut first_trailing_comment = None;
    // A trailing comma goes before a trailing comment: the token's printer puts it there.
    if last_has_no_separator && let Some(closing_token) = closing_token {
      first_trailing_comment = first_comment(member_node.trailing_trivia());
      if let Some(comment) = first_trailing_comment {
        let comma = trailing_comma::print(closing_token, true, c);
        c.state.trailing_comma = Some((comment, comma));
      }
    }

    docs.push(print_func(member, c));

    if last_has_no_separator {
      if let Some(closing_token) = closing_token
        && first_trailing_comment.is_none()
      {
        docs.push(trailing_comma::print(closing_token, false, c));
      }
      continue;
    }

    if x == count - 1 {
      let trailing_separator = list.separator(x);
      // With a trailing comment, or a directive before the closing token, the comma stays as it is.
      if trailing_separator.trailing_trivia().any_comment()
        || closing_token.is_some_and(|it| it.leading_trivia().any_directive())
      {
        docs.push(token::print(trailing_separator, c));
      } else if let Some(closing_token) = closing_token {
        docs.push(trailing_comma::print(closing_token, false, c));
      } else {
        let separator = token::print(trailing_separator, c);
        docs.push(d.if_break(separator, Doc::Null, None));
      }
    } else {
      docs.push(token::print(list.separator(x), c));
      docs.push(after_separator);
    }
  }
  if let Some(code) = unformatted_code
    && !code.is_empty()
  {
    docs.push(Doc::Text(d.str(dotnet_trim(&code))));
  }
  d.concat_vec(docs)
}
