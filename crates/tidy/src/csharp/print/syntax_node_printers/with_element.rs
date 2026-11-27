//! `WithElement`: `with(x)` in a collection expression.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WithElementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.with_keyword(), c);
    argument_list::print(node.argument_list(), c);
  })
}
