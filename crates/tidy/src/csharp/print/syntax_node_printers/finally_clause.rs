//! `FinallyClause`: `finally { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FinallyClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.finally_keyword(), c);
    node::print(node.block().0, c);
  })
}
