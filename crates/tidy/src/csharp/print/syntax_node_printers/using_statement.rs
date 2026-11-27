//! `UsingStatement`: `using (var x = y) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: UsingStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.await_keyword(), c);
      if node.await_keyword().is_none() {
        c.null();
      } else {
        c.text(" ");
      }
      token::print(node.using_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group(|c| {
        c.indent(|c| {
          c.soft_line();
          match node.declaration() {
            Some(declaration) => variable_declaration::print(declaration, c),
            None => c.null(),
          }
          node::print_opt(node.expression(), c);
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
      c.if_break(GroupId::NONE, Context::null, Context::soft_line);
    });
    let statement = node.statement();
    if statement.kind() == SyntaxKind::UsingStatement {
      c.hard_line();
      node::print(statement.0, c);
    } else if statement.kind() == SyntaxKind::Block {
      block::print(BlockSyntax(statement.0), c);
    } else {
      c.indent(|c| {
        c.hard_line();
        node::print(statement.0, c);
      });
    }
  })
}
