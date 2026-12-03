//! `Interpolation`: `{x,10:N2}` of an interpolated string.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: InterpolationSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.open_brace_token(), c);
    node::print(node.expression(), c);
    if let Some(alignment_clause) = node.alignment_clause() {
      token::print_with_suffix(alignment_clause.comma_token(), Doc::Text(" "), c);
      node::print(alignment_clause.value(), c);
    }
    if let Some(format_clause) = node.format_clause() {
      token::print(format_clause.colon_token(), c);
      token::print(format_clause.format_string_token(), c);
    }
    token::print(node.close_brace_token(), c);
  })
}
