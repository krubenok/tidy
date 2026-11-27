//! `TrailingComma`: the comma a list gets when it breaks.

use super::prelude::*;

pub(crate) fn print<'a>(
  closing_token: Token<'a>,
  skip_if_break: bool,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let printed_token = print_comma(c);
  if closing_token.leading_trivia().any_directive() {
    Doc::Null
  } else if skip_if_break {
    printed_token
  } else {
    c.d.if_break(printed_token, Doc::Null, None)
  }
}

/// `Token.Print(SyntaxFactory.Token(SyntaxKind.CommaToken))`. The token's leading trivia is an elastic marker, zero
/// width whitespace, which takes the line that `NextTriviaNeedsLine` asks for.
fn print_comma<'a>(c: &mut Context<'a>) -> Doc<'a> {
  if c.state.next_trivia_needs_line {
    c.state.next_trivia_needs_line = false;
    c.d.concat([Doc::HARD_LINE_FOR_TRIVIA, Doc::Text(",")])
  } else {
    Doc::Text(",")
  }
}
