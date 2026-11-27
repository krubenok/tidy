//! `LockStatement`: `lock (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LockStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let statement = node::print(node.statement().0, c);
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.lock_keyword(), Doc::Text(" "), c),
    token::print(node.open_paren_token(), c),
    node::print(node.expression(), c),
    token::print(node.close_paren_token(), c),
    if node.statement().kind() == SyntaxKind::Block {
      statement
    } else {
      d.indent_of([Doc::HARD_LINE, statement])
    },
  ])
}
