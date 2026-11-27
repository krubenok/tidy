//! `ParenthesizedExpression`: `(x)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParenthesizedExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_paren_token(), c),
    {
      let expression = node::print(node.expression(), c);
      d.indent_of([Doc::SOFT_LINE, expression])
    },
    Doc::SOFT_LINE,
    token::print(node.close_paren_token(), c),
  ])
}
