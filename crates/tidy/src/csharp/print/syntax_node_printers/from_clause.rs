//! `FromClause`: `from x in y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FromClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print_with_suffix(node.from_keyword(), Doc::Text(" "), c);
    match node.type_() {
      Some(type_) => c.concat(|c| {
        node::print(type_, c);
        c.text(" ");
      }),
      None => c.null(),
    }
    token::print_with_suffix(node.identifier(), Doc::Text(" "), c);
    token::print_with_suffix(node.in_keyword(), Doc::Text(" "), c);
    node::print(node.expression(), c);
  })
}
