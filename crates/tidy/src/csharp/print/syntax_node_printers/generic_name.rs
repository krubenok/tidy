//! `GenericName`: `List<int>`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: GenericNameSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([token::print(node.identifier(), c), node::print(node.type_argument_list().0, c)])
}
