//! `ParameterList`: the parameters of a method.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParameterListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  print_with(BaseParameterListSyntax(node.0), node.open_paren_token(), node.close_paren_token(), c)
}

pub(crate) fn print_with<'a>(
  node: BaseParameterListSyntax<'a>,
  open_token: Token<'a>,
  close_token: Token<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(open_token, c),
    if !node.parameters().is_empty() {
      let parameters =
        separated_syntax_list::print(node.parameters(), parameter::print, Doc::LINE, c);
      d.concat([d.indent_of([Doc::SOFT_LINE, parameters]), Doc::SOFT_LINE])
    } else {
      Doc::Null
    },
    token::print(close_token, c),
  ])
}
