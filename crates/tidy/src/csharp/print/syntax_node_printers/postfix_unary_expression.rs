//! `PostfixUnaryExpression`: `x++`, `x!`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: PostfixUnaryExpressionSyntax<'a>, c: &mut Context<'a>) {
  if node.kind() == SyntaxKind::SuppressNullableWarningExpression
    && node.operand().kind() == SyntaxKind::InvocationExpression
  {
    return invocation_expression::print_member_chain(node.0, c);
  }
  c.concat(|c| {
    node::print(node.operand(), c);
    token::print(node.operator_token(), c);
  })
}
