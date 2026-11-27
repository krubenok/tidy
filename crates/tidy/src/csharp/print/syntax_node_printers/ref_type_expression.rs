//! `RefTypeExpression`: `__reftype(x)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RefTypeExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print(node.keyword(), c),
    token::print(node.open_paren_token(), c),
    node::print(node.expression(), c),
    token::print(node.close_paren_token(), c),
  ])
}
