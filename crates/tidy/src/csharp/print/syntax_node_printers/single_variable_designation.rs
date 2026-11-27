//! `SingleVariableDesignation`: `x` in `out var x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SingleVariableDesignationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.identifier(), c)
}
