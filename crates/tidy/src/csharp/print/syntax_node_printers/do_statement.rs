//! `DoStatement`: `do { } while (x);`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DoStatementSyntax<'a>, c: &mut Context<'a>) {
  let is_block = node.statement().kind() == SyntaxKind::Block;
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(
      node.do_keyword(),
      if is_block { Doc::Null } else { Doc::Text(" ") },
      c,
    );
    node::print(node.statement().0, c);
    if is_block {
      c.text(" ")
    } else {
      c.hard_line()
    }
    token::print_with_suffix(node.while_keyword(), Doc::Text(" "), c);
    token::print(node.open_paren_token(), c);
    c.group(|c| {
      c.indent(|c| {
        c.soft_line();
        node::print(node.condition(), c);
      });
      c.soft_line();
    });
    token::print(node.close_paren_token(), c);
    token::print(node.semicolon_token(), c);
  })
}
