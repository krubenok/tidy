//! `FixedStatement`: `fixed (int* p = a) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FixedStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.fixed_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group(|c| {
        c.indent(|c| {
          c.soft_line();
          node::print(node.declaration().0, c);
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
      c.if_break(GroupId::NONE, Context::null, Context::soft_line);
    });
    let statement = node.statement();
    if statement.kind() == SyntaxKind::Block {
      block::print(BlockSyntax(statement.0), c);
    } else {
      c.indent_if(statement.kind() != SyntaxKind::FixedStatement, |c| {
        c.concat(|c| {
          c.hard_line();
          node::print(statement.0, c);
        })
      });
    }
  })
}
