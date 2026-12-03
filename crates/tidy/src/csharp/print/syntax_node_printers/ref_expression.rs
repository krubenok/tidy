//! `RefExpression`: `ref x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: RefExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print_with_suffix(node.ref_keyword(), Doc::Text(" "), c);
    node::print(node.expression(), c);
  })
}
