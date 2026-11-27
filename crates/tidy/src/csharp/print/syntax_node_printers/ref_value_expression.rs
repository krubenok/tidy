//! `RefValueExpression`: `__refvalue(x, int)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RefValueExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print(node.keyword(), c),
    token::print(node.open_paren_token(), c),
    node::print(node.expression(), c),
    token::print_with_suffix(node.comma(), Doc::Text(" "), c),
    node::print(node.type_(), c),
    token::print(node.close_paren_token(), c),
  ])
}
