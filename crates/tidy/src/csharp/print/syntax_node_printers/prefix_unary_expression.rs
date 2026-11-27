//! `PrefixUnaryExpression`: `!x`, `-x`, `++x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: PrefixUnaryExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.operator_token(), c);
    node::print(node.operand(), c);
  })
}
