//! `LockStatement`: `lock (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LockStatementSyntax<'a>, c: &mut Context<'a>) {
  let statement = node::piece(node.statement().0, c);
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(node.lock_keyword(), Doc::Text(" "), c);
    token::print(node.open_paren_token(), c);
    node::print(node.expression(), c);
    token::print(node.close_paren_token(), c);
    if node.statement().kind() == SyntaxKind::Block {
      c.emit(statement);
    } else {
      c.indent(|c| {
        c.hard_line();
        c.emit(statement);
      });
    }
  })
}
