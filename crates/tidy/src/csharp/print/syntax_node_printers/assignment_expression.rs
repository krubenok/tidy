//! `AssignmentExpression`: `a = b`, `a += b` and the like.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AssignmentExpressionSyntax<'a>, c: &mut Context<'a>) {
  let mut possible_new_lines = Doc::Null;
  if let Some(parent) = node.parent()
    && nodes::is_initializer_expression(parent.kind())
    && InitializerExpressionSyntax(parent).expressions().first() != Some(node.0)
  {
    possible_new_lines = extra_new_lines::print(node.0);
  }
  right_hand_side::print(
    node.0,
    |c| {
      c.concat(|c| {
        c.emit(possible_new_lines);
        node::print(node.left(), c);
        c.text(" ");
      })
    },
    |c| token::print(node.operator_token(), c),
    node.right(),
    c,
  )
}
