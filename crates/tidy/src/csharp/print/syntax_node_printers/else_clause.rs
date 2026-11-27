//! `ElseClause`: `else`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ElseClauseSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    token::print(node.else_keyword(), c);
    let statement = node.statement();
    if statement.kind() == SyntaxKind::IfStatement {
      c.concat(|c| {
        c.text(" ");
        if_statement::print(IfStatementSyntax(statement.0), c);
      });
    } else {
      optional_braces::print(statement, c);
    }
  })
}
