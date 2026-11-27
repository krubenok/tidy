//! `MemberBindingExpression`: `.b` in `a?.b`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: MemberBindingExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([token::print(node.operator_token(), c), node::print(node.name().0, c)])
}
