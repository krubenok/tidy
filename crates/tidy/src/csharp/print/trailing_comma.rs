//! `TrailingComma`: the comma a list gets when it breaks.

use super::prelude::*;

/// The doc of a trailing comma, which a token may print later, before its trailing comment.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Comma {
  Null,
  /// The comma, after a line if `NextTriviaNeedsLine` asked for one.
  Text(bool),
  /// `Doc.IfBreak(comma, Doc.Null)`.
  IfBreak(bool),
}

pub(crate) fn print<'a>(
  closing_token: Token<'a>,
  skip_if_break: bool,
  c: &mut Context<'a>,
) -> Comma {
  let printed_token = print_comma(c);
  if closing_token.leading_trivia().any_directive() {
    Comma::Null
  } else if skip_if_break {
    Comma::Text(printed_token)
  } else {
    Comma::IfBreak(printed_token)
  }
}

/// Writes the doc of a trailing comma.
pub(crate) fn emit<'a>(comma: Comma, c: &mut Context<'a>) {
  let printed_token = |c: &mut Context<'a>, line: bool| {
    if line {
      c.concat(|c| {
        c.emit(Doc::HARD_LINE_FOR_TRIVIA);
        c.text(",");
      });
    } else {
      c.text(",");
    }
  };
  match comma {
    Comma::Null => c.null(),
    Comma::Text(line) => printed_token(c, line),
    Comma::IfBreak(line) => c.if_break(GroupId::NONE, |c| printed_token(c, line), Context::null),
  }
}

/// `Token.Print(SyntaxFactory.Token(SyntaxKind.CommaToken))`. The token's leading trivia is an elastic marker, zero
/// width whitespace, which takes the line that `NextTriviaNeedsLine` asks for.
fn print_comma(c: &mut Context<'_>) -> bool {
  if c.state.next_trivia_needs_line {
    c.state.next_trivia_needs_line = false;
    true
  } else {
    false
  }
}
