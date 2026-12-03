//! `DefaultExpression`: `default(int)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DefaultExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.keyword(), c);
    token::print(node.open_paren_token(), c);
    node::print(node.type_(), c);
    token::print(node.close_paren_token(), c);
  })
}
