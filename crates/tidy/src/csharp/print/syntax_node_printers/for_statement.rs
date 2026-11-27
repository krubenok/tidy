//! `ForStatement`: `for (var i = 0; i < n; i++)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ForStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let extra = extra_new_lines::print(node.0);
  let head = d.group_of([
    token::print(node.for_keyword(), c),
    Doc::Text(" "),
    token::print(node.open_paren_token(), c),
    {
      let declaration = match node.declaration() {
        Some(declaration) => variable_declaration::print(declaration, c),
        None => Doc::Null,
      };
      let initializers =
        separated_syntax_list::print(node.initializers(), node::print, Doc::Text(" "), c);
      let first =
        d.group_of([declaration, initializers, token::print(node.first_semicolon_token(), c)]);
      let condition = match node.condition() {
        Some(condition) => {
          let condition = node::print(condition, c);
          d.concat([Doc::LINE, condition])
        }
        None => Doc::LINE,
      };
      let second = token::print(node.second_semicolon_token(), c);
      let incrementors =
        separated_syntax_list::print(node.incrementors(), node::print, Doc::LINE, c);
      d.group_of([
        d.indent_of([
          Doc::SOFT_LINE,
          first,
          condition,
          second,
          Doc::LINE,
          d.group(d.indent(incrementors)),
        ]),
        Doc::SOFT_LINE,
      ])
    },
    token::print(node.close_paren_token(), c),
  ]);
  let statement = node.statement();
  let body = if statement.kind() == SyntaxKind::ForStatement {
    let inner = print(ForStatementSyntax(statement.0), c);
    d.group_of([Doc::HARD_LINE, inner])
  } else {
    optional_braces::print(statement, c)
  };
  d.concat([extra, head, body])
}
