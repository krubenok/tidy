//! `ExpressionElement`: an element of a collection expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ExpressionElementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  node::print(node.expression(), c)
}
