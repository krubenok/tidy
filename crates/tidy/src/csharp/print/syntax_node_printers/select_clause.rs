//! `SelectClause`: `select x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SelectClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.select_keyword(), Doc::Text(" "), c),
    node::print(node.expression(), c),
  ])
}
