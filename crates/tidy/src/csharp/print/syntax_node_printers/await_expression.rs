//! `AwaitExpression`: `await x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AwaitExpressionSyntax<'a>, c: &mut Context<'a>) {
  let precedes_query_expression = node.expression().kind() == SyntaxKind::QueryExpression;
  c.concat(|c| {
    token::print_with_suffix(node.await_keyword(), Doc::Text(" "), c);
    if precedes_query_expression {
      c.indent(|c| {
        c.line();
        node::print(node.expression(), c);
      });
    } else {
      node::print(node.expression(), c);
    }
  })
}
