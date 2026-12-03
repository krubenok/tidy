//! `EqualsValueClause`: `= 1` of a declaration.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: EqualsValueClauseSyntax<'a>, c: &mut Context<'a>) {
  let value = node.value();
  let mut separator = Doc::LINE;
  if token::is_multi_line_raw_string(Some(value)) {
    separator = Doc::Text(" ");
  } else if node.parent().is_some_and(|it| it.kind() == SyntaxKind::PropertyDeclaration)
    && value.kind() != SyntaxKind::AnonymousObjectCreationExpression
  {
    // Keeps the line.
  } else if value.kind() == SyntaxKind::QueryExpression {
    separator = Doc::Null;
  } else if matches!(
    value.kind(),
    SyntaxKind::AnonymousObjectCreationExpression
      | SyntaxKind::AnonymousMethodExpression
      | SyntaxKind::ConditionalExpression
      | SyntaxKind::ObjectCreationExpression
      | SyntaxKind::ParenthesizedLambdaExpression
      | SyntaxKind::InvocationExpression
      | SyntaxKind::SwitchExpression
  ) || nodes::is_initializer_expression(value.kind())
  {
    separator = Doc::Text(" ");
  }
  let indent =
    matches!(separator, Doc::Line(_)) && value.kind() != SyntaxKind::CollectionExpression;
  c.indent_if(indent, |c| {
    c.group(|c| {
      c.text(" ");
      token::print_with_suffix(node.equals_token(), separator, c);
      node::print(value, c);
    })
  })
}
