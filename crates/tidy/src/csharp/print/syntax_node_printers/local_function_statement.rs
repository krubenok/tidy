//! `LocalFunctionStatement`: a function in a method.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LocalFunctionStatementSyntax<'a>, c: &mut Context<'a>) {
  base_method_declaration::print(node.0, c)
}
