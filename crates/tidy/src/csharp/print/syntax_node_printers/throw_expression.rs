//! `ThrowExpression`: `throw x` in an expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ThrowExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print_with_suffix(node.throw_keyword(), Doc::Text(" "), c);
    node::print(node.expression(), c);
  })
}
