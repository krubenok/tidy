//! `ThisExpression`: `this`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ThisExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.token(), c)
}
