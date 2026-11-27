//! `TupleElement`: `int x` of a tuple type.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TupleElementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    node::print(node.type_(), c),
    if node.identifier().is_none() {
      Doc::Null
    } else {
      let identifier = token::print(node.identifier(), c);
      d.concat([Doc::Text(" "), identifier])
    },
  ])
}
