//! `Interpolation`: `{x,10:N2}` of an interpolated string.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: InterpolationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(6);
  docs.push(token::print(node.open_brace_token(), c));
  docs.push(node::print(node.expression(), c));
  if let Some(alignment_clause) = node.alignment_clause() {
    docs.push(token::print_with_suffix(alignment_clause.comma_token(), Doc::Text(" "), c));
    docs.push(node::print(alignment_clause.value(), c));
  }
  if let Some(format_clause) = node.format_clause() {
    docs.push(token::print(format_clause.colon_token(), c));
    docs.push(token::print(format_clause.format_string_token(), c));
  }
  docs.push(token::print(node.close_brace_token(), c));
  d.concat_vec(docs)
}
