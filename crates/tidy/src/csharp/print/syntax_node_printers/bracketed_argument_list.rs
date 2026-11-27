//! `BracketedArgumentList`: `[1, 2]` of an element access.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BracketedArgumentListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_bracket_token(), c),
    {
      let arguments = separated_syntax_list::print(node.arguments(), argument::print, Doc::LINE, c);
      d.indent_of([Doc::SOFT_LINE, arguments])
    },
    Doc::SOFT_LINE,
    token::print(node.close_bracket_token(), c),
  ])
}
