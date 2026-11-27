//! `InterpolatedStringText`: the text of an interpolated string.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: InterpolatedStringTextSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.text_token(), c)
}
