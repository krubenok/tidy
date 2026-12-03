//! `ClassOrStructConstraint`: `class?` and `struct` constraints.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ClassOrStructConstraintSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.class_or_struct_keyword(), c);
    token::print(node.question_token(), c);
  })
}
