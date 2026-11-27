//! `IfStatement`: `if (x) { } else { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: IfStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(8);
  if !node.parent().is_some_and(|it| it.kind() == SyntaxKind::ElseClause) {
    docs.push(extra_new_lines::print(node.0));
  }
  docs.push(token::print(node.if_keyword(), c));
  docs.push(Doc::Text(" "));
  let open = token::print(node.open_paren_token(), c);
  let condition = node::print(node.condition(), c);
  docs.push(d.group_of([
    open,
    d.indent_of([d.if_break(Doc::SOFT_LINE, Doc::Null, None), condition]),
    d.if_break(Doc::SOFT_LINE, Doc::Null, None),
  ]));
  docs.push(token::print(node.close_paren_token(), c));
  docs.push(optional_braces::print(node.statement(), c));
  if let Some(else_clause) = node.else_() {
    docs.push(Doc::HARD_LINE);
    docs.push(node::print(else_clause.0, c));
  }
  d.concat_vec(docs)
}
