//! `TypePattern`: a type in a pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypePatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  node::print(node.type_(), c)
}
