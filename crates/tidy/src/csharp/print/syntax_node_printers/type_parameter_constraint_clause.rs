//! `TypeParameterConstraintClause`: `where T : class`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeParameterConstraintClauseSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print_with_suffix(node.where_keyword(), Doc::Text(" "), c);
    node::print(node.name().0, c);
    c.text(" ");
    token::print_with_suffix(node.colon_token(), Doc::Text(" "), c);
    c.indent(|c| separated_syntax_list::print(node.constraints(), node::print, Doc::LINE, c));
  })
}
