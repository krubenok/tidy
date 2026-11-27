//! `WithExpression`: `x with { A = 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WithExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    node::print(node.expression(), c),
    Doc::Text(" "),
    token::print_with_suffix(node.with_keyword(), Doc::LINE, c),
    node::print(node.initializer().0, c),
  ])
}
