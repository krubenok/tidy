//! `DeclarationPattern`: `int x` in `y is int x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DeclarationPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([node::print(node.type_(), c), Doc::Text(" "), node::print(node.designation(), c)])
}
