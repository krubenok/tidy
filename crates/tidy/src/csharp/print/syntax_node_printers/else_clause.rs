//! `ElseClause`: `else`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ElseClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let else_keyword = token::print(node.else_keyword(), c);
  let statement = node.statement();
  let body = if statement.kind() == SyntaxKind::IfStatement {
    let if_statement = if_statement::print(IfStatementSyntax(statement.0), c);
    d.concat([Doc::Text(" "), if_statement])
  } else {
    optional_braces::print(statement, c)
  };
  d.concat([else_keyword, body])
}
