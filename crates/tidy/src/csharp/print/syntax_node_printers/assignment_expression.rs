//! `AssignmentExpression`: `a = b`, `a += b` and the like.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AssignmentExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut possible_new_lines = Doc::Null;
  if let Some(parent) = node.parent()
    && nodes::is_initializer_expression(parent.kind())
    && InitializerExpressionSyntax(parent).expressions().first() != Some(node.0)
  {
    possible_new_lines = extra_new_lines::print(node.0);
  }
  let left = d.concat([possible_new_lines, node::print(node.left(), c), Doc::Text(" ")]);
  let operator = token::print(node.operator_token(), c);
  right_hand_side::print(node.0, left, operator, node.right(), c)
}
