//! `SpreadElement`: `..x` in a collection expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SpreadElementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.operator_token(), c),
    Doc::Text(" "),
    node::print(node.expression(), c),
  ])
}
