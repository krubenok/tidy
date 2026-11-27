//! `TryStatement`: `try { } catch { } finally { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TryStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(8);
  docs.push(extra_new_lines::print(node.0));
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(token::print(node.try_keyword(), c));
  docs.push(block::print(node.block(), c));
  let catches = node.catches();
  docs.push(if catches.is_empty() { Doc::Null } else { Doc::HARD_LINE });
  let mut printed = d.vec(catches.len() * 2);
  for (index, catch) in catches.iter().enumerate() {
    if index != 0 {
      printed.push(Doc::HARD_LINE);
    }
    printed.push(catch_clause::print(catch, c));
  }
  docs.push(d.concat_vec(printed));
  if let Some(finally) = node.finally() {
    docs.push(Doc::HARD_LINE);
    docs.push(finally_clause::print(finally, c));
  }
  d.concat_vec(docs)
}
