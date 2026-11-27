//! `TupleElement`: `int x` of a tuple type.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TupleElementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.type_(), c);
    if node.identifier().is_none() {
      c.null();
    } else {
      c.concat(|c| {
        c.text(" ");
        token::print(node.identifier(), c);
      });
    }
  })
}
