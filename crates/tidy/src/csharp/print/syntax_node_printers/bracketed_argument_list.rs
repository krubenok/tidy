//! `BracketedArgumentList`: `[1, 2]` of an element access.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BracketedArgumentListSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print(node.open_bracket_token(), c);
    c.indent(|c| {
      c.soft_line();
      separated_syntax_list::print(node.arguments(), argument::print, Doc::LINE, c);
    });
    c.soft_line();
    token::print(node.close_bracket_token(), c);
  })
}
