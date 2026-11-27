//! `EnumMemberDeclaration`: `A = 1` of an enum.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: EnumMemberDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(4);
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(modifiers::print(node.modifiers(), c));
  docs.push(token::print(node.identifier(), c));
  if let Some(equals_value) = node.equals_value() {
    docs.push(equals_value_clause::print(equals_value, c));
  }
  d.concat_vec(docs)
}
