//! `WhereClause`: `where x` of a query.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhereClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.where_keyword(), c);
      c.indent(|c| {
        c.line();
        node::print(node.condition(), c);
      });
    });
  })
}
