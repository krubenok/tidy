//! `DiscardPattern`: `_` in a pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DiscardPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.underscore_token(), c)
}
