//! `ElementBindingExpression`: `[1]` in `a?[1]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ElementBindingExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  node::print(node.argument_list().0, c)
}
