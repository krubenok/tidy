//! `ArrayType`: `int[]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrayTypeSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.element_type(), c);
    c.concat(|c| {
      for rank in node.rank_specifiers().iter() {
        node::print(rank.0, c);
      }
    });
  })
}
