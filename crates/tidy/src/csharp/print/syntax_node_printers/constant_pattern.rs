//! `ConstantPattern`: `1` in `x is 1`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ConstantPatternSyntax<'a>, c: &mut Context<'a>) {
  node::print(node.expression(), c)
}
