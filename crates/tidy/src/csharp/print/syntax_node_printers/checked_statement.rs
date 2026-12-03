//! `CheckedStatement`: `checked { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CheckedStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.keyword(), c);
    block::print(node.block(), c);
  })
}
