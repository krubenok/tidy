//! `WhileStatement`: `while (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhileStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let extra = extra_new_lines::print(node.0);
  let head = d.group_of([
    token::print(node.while_keyword(), c),
    Doc::Text(" "),
    token::print(node.open_paren_token(), c),
    {
      let condition = node::print(node.condition(), c);
      d.group_of([d.indent_of([Doc::SOFT_LINE, condition]), Doc::SOFT_LINE])
    },
    token::print(node.close_paren_token(), c),
  ]);
  let statement = node.statement();
  let body = if statement.kind() == SyntaxKind::WhileStatement {
    let inner = print(WhileStatementSyntax(statement.0), c);
    d.group_of([Doc::HARD_LINE, inner])
  } else {
    optional_braces::print(statement, c)
  };
  d.concat([extra, head, body])
}
