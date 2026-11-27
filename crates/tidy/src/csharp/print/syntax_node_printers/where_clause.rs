//! `WhereClause`: `where x` of a query.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhereClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let extra = extra_new_lines::print(node.0);
  let keyword = token::print(node.where_keyword(), c);
  let condition = node::print(node.condition(), c);
  d.concat([extra, d.group_of([keyword, d.indent_of([Doc::LINE, condition])])])
}
