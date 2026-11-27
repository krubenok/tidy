//! `QueryBody`: the clauses of a query.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QueryBodySyntax<'a>, c: &mut Context<'a>) {
  let clauses = node.clauses();
  c.concat(|c| {
    c.concat(|c| {
      for (index, clause) in clauses.iter().enumerate() {
        if index != 0 {
          c.line();
        }
        node::print(clause, c);
      }
    });
    if !clauses.is_empty() {
      c.line();
    }
    node::print(node.select_or_group(), c);
    if let Some(continuation) = node.continuation() {
      c.text(" ");
      query_continuation::print(continuation, c);
    }
  })
}
