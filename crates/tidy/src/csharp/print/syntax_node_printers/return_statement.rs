//! `ReturnStatement`: `return x;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ReturnStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let expression = node.expression();
  d.group_of([
    extra_new_lines::print(node.0),
    token::print_with_suffix(
      node.return_keyword(),
      if expression.is_some() { Doc::Text(" ") } else { Doc::Null },
      c,
    ),
    match expression {
      Some(expression) => {
        let printed = node::print(expression, c);
        if (nodes::is_binary_expression(expression.kind())
          || expression.kind() == SyntaxKind::QueryExpression)
          && !binary_expression::is_coalesce_with_non_binary_left(expression)
        {
          d.indent(printed)
        } else {
          printed
        }
      }
      None => Doc::Null,
    },
    token::print(node.semicolon_token(), c),
  ])
}
