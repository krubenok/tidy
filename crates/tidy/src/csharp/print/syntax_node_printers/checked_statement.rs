//! `CheckedStatement`: `checked { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CheckedStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([token::print(node.keyword(), c), block::print(node.block(), c)])
}
