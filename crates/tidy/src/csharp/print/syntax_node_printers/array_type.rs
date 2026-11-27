//! `ArrayType`: `int[]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrayTypeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let element_type = node::print(node.element_type(), c);
  let mut ranks = d.vec(node.rank_specifiers().len());
  for rank in node.rank_specifiers().iter() {
    ranks.push(node::print(rank.0, c));
  }
  d.concat([element_type, d.concat_vec(ranks)])
}
