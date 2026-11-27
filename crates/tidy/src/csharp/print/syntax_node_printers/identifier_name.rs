//! `IdentifierName`: a name.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: IdentifierNameSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.identifier(), c)
}
