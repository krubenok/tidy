//! `GotoStatement`: `goto x;`, `goto case 1;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: GotoStatementSyntax<'a>, c: &mut Context<'a>) {
  let expression = node.expression().map(|expression| node::piece(expression, c));
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print(node.goto_keyword(), c);
    if node.case_or_default_keyword().is_none() {
      c.null()
    } else {
      c.text(" ")
    }
    token::print(node.case_or_default_keyword(), c);
    match expression {
      Some(expression) => c.concat(|c| {
        c.text(" ");
        c.emit(expression);
      }),
      None => c.null(),
    }
    token::print(node.semicolon_token(), c);
  })
}
