//! `EnumMemberDeclaration`: `A = 1` of an enum.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: EnumMemberDeclarationSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print(node.modifiers(), c);
    token::print(node.identifier(), c);
    if let Some(equals_value) = node.equals_value() {
      equals_value_clause::print(equals_value, c);
    }
  })
}
