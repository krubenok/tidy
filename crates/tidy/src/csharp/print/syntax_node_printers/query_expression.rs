//! `QueryExpression`: `from x in y select x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QueryExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    from_clause::print(node.from_clause(), c),
    Doc::LINE,
    query_body::print(node.body(), c),
  ])
}
