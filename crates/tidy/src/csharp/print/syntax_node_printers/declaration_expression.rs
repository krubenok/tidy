//! `DeclarationExpression`: `var x` in `out var x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DeclarationExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.type_(), c);
    c.text(" ");
    node::print(node.designation(), c);
  })
}
