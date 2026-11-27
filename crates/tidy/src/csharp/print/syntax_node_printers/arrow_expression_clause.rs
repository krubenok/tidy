//! `ArrowExpressionClause`: `=> x` of a member.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrowExpressionClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  if token::is_multi_line_raw_string(Some(node.expression())) {
    return d.concat([
      Doc::Text(" "),
      token::print_with_suffix(node.arrow_token(), Doc::Text(" "), c),
      node::print(node.expression(), c),
    ]);
  }
  d.group(d.indent_of([
    Doc::Text(" "),
    token::print_with_suffix(node.arrow_token(), Doc::LINE, c),
    node::print(node.expression(), c),
  ]))
}
