//! `ArrowExpressionClause`: `=> x` of a member.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrowExpressionClauseSyntax<'a>, c: &mut Context<'a>) {
  if token::is_multi_line_raw_string(Some(node.expression())) {
    return c.concat(|c| {
      c.text(" ");
      token::print_with_suffix(node.arrow_token(), Doc::Text(" "), c);
      node::print(node.expression(), c);
    });
  }
  c.group(|c| {
    c.indent(|c| {
      c.text(" ");
      token::print_with_suffix(node.arrow_token(), Doc::LINE, c);
      node::print(node.expression(), c);
    })
  })
}
