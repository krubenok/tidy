//! `StackAllocArrayCreationExpression`: `stackalloc int[10]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: StackAllocArrayCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print_with_suffix(node.stack_alloc_keyword(), Doc::Text(" "), c),
    node::print(node.type_(), c),
    initializer_expression::print_optional_with_line(node.initializer(), c),
  ])
}
