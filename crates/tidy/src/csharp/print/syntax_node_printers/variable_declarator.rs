//! `VariableDeclarator`: `x = 1` of a declaration.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: VariableDeclaratorSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.identifier(), c);
    if let Some(argument_list) = node.argument_list() {
      bracketed_argument_list::print(argument_list, c);
    }
    if let Some(initializer) = node.initializer() {
      equals_value_clause::print(initializer, c);
    }
  })
}
