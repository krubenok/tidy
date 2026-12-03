//! `QualifiedName`: `A.B`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QualifiedNameSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.left(), c);
    token::print(node.dot_token(), c);
    node::print(node.right().0, c);
  })
}
