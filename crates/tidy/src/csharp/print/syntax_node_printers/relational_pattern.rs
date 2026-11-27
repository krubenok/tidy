//! `RelationalPattern`: `> 1`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RelationalPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print_with_suffix(node.operator_token(), Doc::Text(" "), c),
    node::print(node.expression(), c),
  ])
}
