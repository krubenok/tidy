//! `IfStatement`: `if (x) { } else { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: IfStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    if !node.parent().is_some_and(|it| it.kind() == SyntaxKind::ElseClause) {
      c.emit(extra_new_lines::print(node.0));
    }
    token::print(node.if_keyword(), c);
    c.text(" ");
    c.group(|c| {
      token::print(node.open_paren_token(), c);
      c.indent(|c| {
        c.if_break(GroupId::NONE, Context::soft_line, Context::null);
        node::print(node.condition(), c);
      });
      c.if_break(GroupId::NONE, Context::soft_line, Context::null);
    });
    token::print(node.close_paren_token(), c);
    optional_braces::print(node.statement(), c);
    if let Some(else_clause) = node.else_() {
      c.hard_line();
      node::print(else_clause.0, c);
    }
  })
}
