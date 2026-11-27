//! `PredefinedType`: `int`, `string`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: PredefinedTypeSyntax<'a>, c: &mut Context<'a>) {
  token::print(node.keyword(), c)
}
