//! `NullableType`: `int?`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: NullableTypeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([node::print(node.element_type(), c), token::print(node.question_token(), c)])
}
