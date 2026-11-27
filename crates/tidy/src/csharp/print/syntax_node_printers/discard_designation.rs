//! `DiscardDesignation`: `_` in `out _`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DiscardDesignationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.underscore_token(), c)
}
