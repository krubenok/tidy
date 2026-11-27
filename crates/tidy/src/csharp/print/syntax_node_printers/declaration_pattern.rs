//! `DeclarationPattern`: `int x` in `y is int x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DeclarationPatternSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.type_(), c);
    c.text(" ");
    node::print(node.designation(), c);
  })
}
