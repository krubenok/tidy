//! `LocalDeclarationStatement`: `var x = 1;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LocalDeclarationStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.await_keyword(), Doc::Text(" "), c),
    token::print_with_suffix(node.using_keyword(), Doc::Text(" "), c),
    modifiers::print(node.modifiers(), c),
    variable_declaration::print(node.declaration(), c),
    token::print(node.semicolon_token(), c),
  ])
}
