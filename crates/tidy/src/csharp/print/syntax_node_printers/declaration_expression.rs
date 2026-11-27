//! `DeclarationExpression`: `var x` in `out var x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DeclarationExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([node::print(node.type_(), c), Doc::Text(" "), node::print(node.designation(), c)])
}
