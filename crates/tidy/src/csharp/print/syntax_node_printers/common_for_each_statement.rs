//! `CommonForEachStatement`: `foreach (var x in y)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CommonForEachStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let variable = match node.kind() {
    SyntaxKind::ForEachStatement => {
      let for_each = ForEachStatementSyntax(node.0);
      d.concat([
        node::print(for_each.type_(), c),
        Doc::Text(" "),
        token::print(for_each.identifier(), c),
      ])
    }
    SyntaxKind::ForEachVariableStatement => {
      node::print(ForEachVariableStatementSyntax(node.0).variable(), c)
    }
    _ => Doc::Null,
  };
  let extra = extra_new_lines::print(node.0);
  let head = d.group_of([
    token::print(node.await_keyword(), c),
    if node.await_keyword().is_none() { Doc::Null } else { Doc::Text(" ") },
    token::print(node.for_each_keyword(), c),
    Doc::Text(" "),
    token::print(node.open_paren_token(), c),
    {
      let in_keyword = token::print(node.in_keyword(), c);
      let expression = node::print(node.expression(), c);
      d.group_of([
        d.indent_of([
          Doc::SOFT_LINE,
          variable,
          Doc::Text(" "),
          in_keyword,
          Doc::Text(" "),
          expression,
        ]),
        Doc::SOFT_LINE,
      ])
    },
    token::print(node.close_paren_token(), c),
  ]);
  let statement = node.statement();
  let body = if nodes::is_common_for_each_statement(statement.kind()) {
    let inner = print(CommonForEachStatementSyntax(statement.0), c);
    d.group_of([Doc::HARD_LINE, inner])
  } else {
    optional_braces::print(statement, c)
  };
  d.concat([extra, head, body])
}
