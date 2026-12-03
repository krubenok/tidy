//! `LiteralExpression`: `1`, `"a"`, `true`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LiteralExpressionSyntax<'a>, c: &mut Context<'a>) {
  token::print(node.token(), c)
}
