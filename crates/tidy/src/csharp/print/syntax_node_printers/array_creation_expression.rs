//! `ArrayCreationExpression`: `new int[] { 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrayCreationExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print_with_suffix(node.new_keyword(), Doc::Text(" "), c),
    node::print(node.type_().0, c),
    initializer_expression::print_optional_with_line(node.initializer(), c),
  ])
}
