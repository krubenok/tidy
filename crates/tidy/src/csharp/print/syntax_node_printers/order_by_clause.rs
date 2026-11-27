//! `OrderByClause`: `orderby x descending`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: OrderByClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print(node.order_by_keyword(), c),
    separated_syntax_list::print(node.orderings(), print_ordering, Doc::Null, c),
  ])
}

fn print_ordering<'a>(node: OrderingSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let keyword = node.ascending_or_descending_keyword();
  d.concat([
    Doc::Text(" "),
    node::print(node.expression(), c),
    if keyword.text().is_empty() { Doc::Null } else { Doc::Text(" ") },
    token::print(keyword, c),
  ])
}
