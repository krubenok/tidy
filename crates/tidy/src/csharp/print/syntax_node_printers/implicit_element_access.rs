//! `ImplicitElementAccess`: `[1] = x` in an object initializer.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ImplicitElementAccessSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  node::print(node.argument_list().0, c)
}
