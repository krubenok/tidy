//! `RefType`: `ref readonly int`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RefTypeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print_with_suffix(node.ref_keyword(), Doc::Text(" "), c),
    token::print_with_suffix(node.read_only_keyword(), Doc::Text(" "), c),
    node::print(node.type_(), c),
  ])
}
