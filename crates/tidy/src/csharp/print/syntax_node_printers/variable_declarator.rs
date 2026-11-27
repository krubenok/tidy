//! `VariableDeclarator`: `x = 1` of a declaration.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: VariableDeclaratorSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(3);
  docs.push(token::print(node.identifier(), c));
  if let Some(argument_list) = node.argument_list() {
    docs.push(bracketed_argument_list::print(argument_list, c));
  }
  if let Some(initializer) = node.initializer() {
    docs.push(equals_value_clause::print(initializer, c));
  }
  d.concat_vec(docs)
}
