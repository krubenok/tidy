//! `ParenthesizedPattern`: `(a or b)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParenthesizedPatternSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print(node.open_paren_token(), c);
    c.indent(|c| {
      c.soft_line();
      node::print(node.pattern(), c);
    });
    c.soft_line();
    token::print(node.close_paren_token(), c);
  })
}
