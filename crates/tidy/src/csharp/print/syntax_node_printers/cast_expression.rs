//! `CastExpression`: `(int)x`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CastExpressionSyntax<'a>, c: &mut Context<'a>) {
  let expression = node.expression();
  let flat = expression.kind() == SyntaxKind::ParenthesizedExpression
    || token::is_multi_line_raw_string(Some(expression))
    || ((expression.kind() == SyntaxKind::IdentifierName
      || (expression.kind() == SyntaxKind::InvocationExpression
        && InvocationExpressionSyntax(expression).expression().kind()
          == SyntaxKind::IdentifierName))
      && node.type_().kind() != SyntaxKind::GenericName);
  if flat {
    c.concat(|c| {
      token::print(node.open_paren_token(), c);
      node::print(node.type_(), c);
      token::print(node.close_paren_token(), c);
      node::print(expression, c);
    })
  } else {
    c.group(|c| {
      token::print(node.open_paren_token(), c);
      node::print(node.type_(), c);
      token::print(node.close_paren_token(), c);
      c.indent(|c| {
        c.soft_line();
        node::print(expression, c);
      });
    })
  }
}
