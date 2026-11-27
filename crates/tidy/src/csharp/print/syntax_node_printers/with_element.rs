//! `WithElement`: `with(x)` in a collection expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WithElementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([token::print(node.with_keyword(), c), argument_list::print(node.argument_list(), c)])
}
