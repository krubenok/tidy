//! `QueryContinuation`: `into x ...` of a query.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: QueryContinuationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print_with_suffix(node.into_keyword(), Doc::Text(" "), c),
    token::print_with_suffix(node.identifier(), Doc::LINE, c),
    query_body::print(node.body(), c),
  ])
}
