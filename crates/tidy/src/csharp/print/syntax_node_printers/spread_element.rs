//! `SpreadElement`: `..x` in a collection expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SpreadElementSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print(node.operator_token(), c);
    c.text(" ");
    node::print(node.expression(), c);
  })
}
