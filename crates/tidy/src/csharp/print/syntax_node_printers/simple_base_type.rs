//! `SimpleBaseType`: a base type.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SimpleBaseTypeSyntax<'a>, c: &mut Context<'a>) {
  node::print(node.type_(), c)
}
