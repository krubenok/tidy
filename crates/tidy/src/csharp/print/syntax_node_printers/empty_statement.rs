//! `EmptyStatement`: `;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: EmptyStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.semicolon_token(), c)
}
