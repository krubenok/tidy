//! `DefaultConstraint`: `default`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DefaultConstraintSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  token::print(node.default_keyword(), c)
}
