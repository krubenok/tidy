//! `QueryExpression`: `from x in y select x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QueryExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    from_clause::print(node.from_clause(), c);
    c.line();
    query_body::print(node.body(), c);
  })
}
