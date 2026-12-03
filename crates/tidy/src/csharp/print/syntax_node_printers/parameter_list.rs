//! `ParameterList`: the parameters of a method.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParameterListSyntax<'a>, c: &mut Context<'a>) {
  print_with(BaseParameterListSyntax(node.0), node.open_paren_token(), node.close_paren_token(), c)
}

pub(crate) fn print_with<'a>(
  node: BaseParameterListSyntax<'a>,
  open_token: Token<'a>,
  close_token: Token<'a>,
  c: &mut Context<'a>,
) {
  c.group(|c| {
    token::print(open_token, c);
    if !node.parameters().is_empty() {
      c.concat(|c| {
        c.indent(|c| {
          c.soft_line();
          separated_syntax_list::print(node.parameters(), parameter::print, Doc::LINE, c);
        });
        c.soft_line();
      });
    } else {
      c.null();
    }
    token::print(close_token, c);
  })
}
