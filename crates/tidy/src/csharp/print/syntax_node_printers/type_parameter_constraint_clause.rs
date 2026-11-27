//! `TypeParameterConstraintClause`: `where T : class`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: TypeParameterConstraintClauseSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print_with_suffix(node.where_keyword(), Doc::Text(" "), c),
    node::print(node.name().0, c),
    Doc::Text(" "),
    token::print_with_suffix(node.colon_token(), Doc::Text(" "), c),
    {
      let constraints = separated_syntax_list::print(node.constraints(), node::print, Doc::LINE, c);
      d.indent(constraints)
    },
  ])
}
