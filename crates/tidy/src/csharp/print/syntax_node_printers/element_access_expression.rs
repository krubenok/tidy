//! `ElementAccessExpression`: `a[1]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ElementAccessExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.expression(), c);
    node::print(node.argument_list().0, c);
  })
}
