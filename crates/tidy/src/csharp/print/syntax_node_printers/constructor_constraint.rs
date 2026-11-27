//! `ConstructorConstraint`: `new()`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ConstructorConstraintSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print(node.new_keyword(), c),
    token::print(node.open_paren_token(), c),
    token::print(node.close_paren_token(), c),
  ])
}
