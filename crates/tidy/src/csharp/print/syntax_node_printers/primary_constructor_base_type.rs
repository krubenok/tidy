//! `PrimaryConstructorBaseType`: `B(x)` in `class A(int x) : B(x)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: PrimaryConstructorBaseTypeSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.type_(), c);
    argument_list::print(node.argument_list(), c);
  })
}
