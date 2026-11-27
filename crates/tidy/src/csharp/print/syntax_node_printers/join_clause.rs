//! `JoinClause`: `join x in y on a equals b into z`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: JoinClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print_with_suffix(node.join_keyword(), Doc::Text(" "), c);
      match node.type_() {
        Some(type_) => c.concat(|c| {
          node::print(type_, c);
          c.text(" ");
        }),
        None => c.null(),
      }
      token::print_with_suffix(node.identifier(), Doc::Text(" "), c);
      token::print_with_suffix(node.in_keyword(), Doc::Text(" "), c);
      node::print(node.in_expression(), c);
      c.indent(|c| {
        c.line();
        token::print_with_suffix(node.on_keyword(), Doc::Text(" "), c);
        node::print(node.left_expression(), c);
        c.text(" ");
        token::print_with_suffix(node.equals_keyword(), Doc::Text(" "), c);
        node::print(node.right_expression(), c);
        match node.into() {
          Some(into) => c.concat(|c| {
            c.line();
            token::print_with_suffix(into.into_keyword(), Doc::Text(" "), c);
            token::print(into.identifier(), c);
          }),
          None => c.null(),
        }
      });
    });
  })
}
