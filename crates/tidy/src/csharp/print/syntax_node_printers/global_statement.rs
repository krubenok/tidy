//! `GlobalStatement`: a statement at the top of a file.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: GlobalStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    modifiers::print(node.modifiers(), c),
    node::print(node.statement().0, c),
  ])
}
