//! `RangeExpression`: `a..b`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RangeExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    node::print_opt(node.left_operand(), c),
    token::print(node.operator_token(), c),
    node::print_opt(node.right_operand(), c),
  ])
}
