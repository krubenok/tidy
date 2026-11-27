//! `TypeConstraint`: a type in a `where` clause.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeConstraintSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  node::print(node.type_(), c)
}
