//! `UnsafeStatement`: `unsafe { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: UnsafeStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print(node.unsafe_keyword(), c);
    node::print(node.block().0, c);
  })
}
