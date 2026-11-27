//! `WhileStatement`: `while (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhileStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.while_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group(|c| {
        c.indent(|c| {
          c.soft_line();
          node::print(node.condition(), c);
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
    });
    let statement = node.statement();
    if statement.kind() == SyntaxKind::WhileStatement {
      c.group(|c| {
        c.hard_line();
        print(WhileStatementSyntax(statement.0), c);
      });
    } else {
      optional_braces::print(statement, c);
    }
  })
}
