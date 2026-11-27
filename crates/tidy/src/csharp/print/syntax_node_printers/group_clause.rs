//! `GroupClause`: `group x by y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: GroupClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.group_keyword(), Doc::Text(" "), c),
    node::print(node.group_expression(), c),
    Doc::Text(" "),
    token::print_with_suffix(node.by_keyword(), Doc::Text(" "), c),
    node::print(node.by_expression(), c),
  ])
}
