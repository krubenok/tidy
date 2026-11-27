//! `PrefixUnaryExpression`: `!x`, `-x`, `++x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: PrefixUnaryExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([token::print(node.operator_token(), c), node::print(node.operand(), c)])
}
