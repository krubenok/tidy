//! `ParenthesizedVariableDesignation`: `(a, b)` in `var (a, b) = x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParenthesizedVariableDesignationSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print(node.open_paren_token(), c);
    c.indent(|c| {
      c.soft_line();
      separated_syntax_list::print(node.variables(), node::print, Doc::LINE, c);
    });
    c.soft_line();
    token::print(node.close_paren_token(), c);
  })
}
