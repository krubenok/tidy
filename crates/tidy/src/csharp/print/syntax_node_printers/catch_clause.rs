//! `CatchClause`: `catch (Exception e) when (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CatchClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.catch_keyword(), c);
    c.group(|c| {
      match node.declaration() {
        Some(declaration) => c.concat(|c| {
          c.text(" ");
          token::print(declaration.open_paren_token(), c);
          node::print(declaration.type_(), c);
          if declaration.identifier().is_none() {
            c.null()
          } else {
            c.text(" ")
          }
          token::print(declaration.identifier(), c);
          token::print(declaration.close_paren_token(), c);
        }),
        None => c.null(),
      }
      match node.filter() {
        Some(filter) => c.indent(|c| {
          c.line();
          token::print_with_suffix(filter.when_keyword(), Doc::Text(" "), c);
          token::print(filter.open_paren_token(), c);
          c.group(|c| {
            c.indent(|c| node::print(filter.filter_expression(), c));
            c.soft_line();
          });
          token::print(filter.close_paren_token(), c);
        }),
        None => c.null(),
      }
    });
    block::print(node.block(), c);
  })
}
