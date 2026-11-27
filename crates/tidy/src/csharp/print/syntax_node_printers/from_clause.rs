//! `FromClause`: `from x in y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FromClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print_with_suffix(node.from_keyword(), Doc::Text(" "), c),
    match node.type_() {
      Some(type_) => {
        let type_ = node::print(type_, c);
        d.concat([type_, Doc::Text(" ")])
      }
      None => Doc::Null,
    },
    token::print_with_suffix(node.identifier(), Doc::Text(" "), c),
    token::print_with_suffix(node.in_keyword(), Doc::Text(" "), c),
    node::print(node.expression(), c),
  ])
}
