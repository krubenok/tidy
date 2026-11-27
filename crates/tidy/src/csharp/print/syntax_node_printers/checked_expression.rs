//! `CheckedExpression`: `checked(x)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CheckedExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let keyword = token::print(node.keyword(), c);
  let open = token::print(node.open_paren_token(), c);
  let expression = node::print(node.expression(), c);
  d.concat([
    keyword,
    d.group_of([
      open,
      d.indent_of([Doc::SOFT_LINE, expression]),
      Doc::SOFT_LINE,
      token::print(node.close_paren_token(), c),
    ]),
  ])
}
