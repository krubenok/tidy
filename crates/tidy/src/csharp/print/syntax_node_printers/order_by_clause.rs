//! `OrderByClause`: `orderby x descending`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: OrderByClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print(node.order_by_keyword(), c);
    separated_syntax_list::print(node.orderings(), print_ordering, Doc::Null, c);
  })
}

fn print_ordering<'a>(node: OrderingSyntax<'a>, c: &mut Context<'a>) {
  let keyword = node.ascending_or_descending_keyword();
  c.concat(|c| {
    c.text(" ");
    node::print(node.expression(), c);
    if keyword.text().is_empty() {
      c.null()
    } else {
      c.text(" ")
    }
    token::print(keyword, c);
  })
}
