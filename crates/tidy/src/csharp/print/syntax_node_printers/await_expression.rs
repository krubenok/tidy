//! `AwaitExpression`: `await x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AwaitExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let precedes_query_expression = node.expression().kind() == SyntaxKind::QueryExpression;
  let keyword = token::print_with_suffix(node.await_keyword(), Doc::Text(" "), c);
  let expression = node::print(node.expression(), c);
  d.concat([
    keyword,
    if precedes_query_expression { d.indent_of([Doc::LINE, expression]) } else { expression },
  ])
}
