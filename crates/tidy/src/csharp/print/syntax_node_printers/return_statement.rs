//! `ReturnStatement`: `return x;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ReturnStatementSyntax<'a>, c: &mut Context<'a>) {
  let expression = node.expression();
  c.group(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(
      node.return_keyword(),
      if expression.is_some() { Doc::Text(" ") } else { Doc::Null },
      c,
    );
    match expression {
      Some(expression) => c.indent_if(
        (nodes::is_binary_expression(expression.kind())
          || expression.kind() == SyntaxKind::QueryExpression)
          && !binary_expression::is_coalesce_with_non_binary_left(expression),
        |c| node::print(expression, c),
      ),
      None => c.null(),
    }
    token::print(node.semicolon_token(), c);
  })
}
