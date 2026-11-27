//! `EqualsValueClause`: `= 1` of a declaration.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: EqualsValueClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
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
  let result = d.group_of([
    Doc::Text(" "),
    token::print_with_suffix(node.equals_token(), separator, c),
    node::print(value, c),
  ]);
  if separator.is_line() && value.kind() != SyntaxKind::CollectionExpression {
    d.indent(result)
  } else {
    result
  }
}
