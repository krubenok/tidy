//! `ImplicitObjectCreationExpression`: `new()`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ImplicitObjectCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let printed = d.group_of([
    token::print(node.new_keyword(), c),
    argument_list::print(node.argument_list(), c),
    initializer_expression::print_optional_with_line(node.initializer(), c),
  ]);
  object_creation_expression::break_parent_if_nested(
    BaseObjectCreationExpressionSyntax(node.0),
    printed,
    c,
  )
}
