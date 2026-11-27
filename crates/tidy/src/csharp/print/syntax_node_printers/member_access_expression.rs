//! `MemberAccessExpression`: `a.b`, a member chain.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: MemberAccessExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  invocation_expression::print_member_chain(node.0, c)
}
