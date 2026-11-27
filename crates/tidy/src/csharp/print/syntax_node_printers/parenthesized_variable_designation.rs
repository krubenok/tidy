//! `ParenthesizedVariableDesignation`: `(a, b)` in `var (a, b) = x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ParenthesizedVariableDesignationSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_paren_token(), c),
    {
      let variables = separated_syntax_list::print(node.variables(), node::print, Doc::LINE, c);
      d.indent_of([Doc::SOFT_LINE, variables])
    },
    Doc::SOFT_LINE,
    token::print(node.close_paren_token(), c),
  ])
}
