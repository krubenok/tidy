//! `JoinClause`: `join x in y on a equals b into z`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: JoinClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let extra = extra_new_lines::print(node.0);
  let join = d.group_of([
    token::print_with_suffix(node.join_keyword(), Doc::Text(" "), c),
    match node.type_() {
      Some(type_) => {
        let type_ = node::print(type_, c);
        d.concat([type_, Doc::Text(" ")])
      }
      None => Doc::Null,
    },
    token::print_with_suffix(node.identifier(), Doc::Text(" "), c),
    token::print_with_suffix(node.in_keyword(), Doc::Text(" "), c),
    node::print(node.in_expression(), c),
    d.indent_of([
      Doc::LINE,
      token::print_with_suffix(node.on_keyword(), Doc::Text(" "), c),
      node::print(node.left_expression(), c),
      Doc::Text(" "),
      token::print_with_suffix(node.equals_keyword(), Doc::Text(" "), c),
      node::print(node.right_expression(), c),
      match node.into() {
        Some(into) => d.concat([
          Doc::LINE,
          token::print_with_suffix(into.into_keyword(), Doc::Text(" "), c),
          token::print(into.identifier(), c),
        ]),
        None => Doc::Null,
      },
    ]),
  ]);
  d.concat([extra, join])
}
