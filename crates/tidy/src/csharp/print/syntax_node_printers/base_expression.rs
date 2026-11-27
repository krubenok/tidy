//! `BaseExpression`: `base`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BaseExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.token(), c)
}
