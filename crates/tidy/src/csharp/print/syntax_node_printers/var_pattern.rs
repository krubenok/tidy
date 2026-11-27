//! `VarPattern`: `var x` in a pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: VarPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print_with_suffix(node.var_keyword(), Doc::Text(" "), c),
    node::print(node.designation(), c),
  ])
}
