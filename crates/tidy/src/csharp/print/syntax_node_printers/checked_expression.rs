//! `CheckedExpression`: `checked(x)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CheckedExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.keyword(), c);
    c.group(|c| {
      token::print(node.open_paren_token(), c);
      c.indent(|c| {
        c.soft_line();
        node::print(node.expression(), c);
      });
      c.soft_line();
      token::print(node.close_paren_token(), c);
    });
  })
}
