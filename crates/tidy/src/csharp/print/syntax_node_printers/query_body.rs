//! `QueryBody`: the clauses of a query.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QueryBodySyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(5);
  let clauses = node.clauses();
  let mut printed = d.vec(clauses.len() * 2);
  for (index, clause) in clauses.iter().enumerate() {
    if index != 0 {
      printed.push(Doc::LINE);
    }
    printed.push(node::print(clause, c));
  }
  docs.push(d.concat_vec(printed));
  if !clauses.is_empty() {
    docs.push(Doc::LINE);
  }
  docs.push(node::print(node.select_or_group(), c));
  if let Some(continuation) = node.continuation() {
    docs.push(Doc::Text(" "));
    docs.push(query_continuation::print(continuation, c));
  }
  d.concat_vec(docs)
}
