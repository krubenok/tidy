//! `IsPatternExpression`: `x is int y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: IsPatternExpressionSyntax<'a>, c: &mut Context<'a>) {
  if !node.parent().is_some_and(|it| {
    matches!(
      it.kind(),
      SyntaxKind::IfStatement | SyntaxKind::ParenthesizedExpression | SyntaxKind::EqualsValueClause
    )
  }) {
    return c.group(|c| {
      node::print(node.expression(), c);
      c.indent(|c| {
        c.line();
        token::print(node.is_keyword(), c);
        c.text(" ");
        node::print(node.pattern(), c);
      });
    });
  }
  if node.pattern().kind() != SyntaxKind::RecursivePattern {
    return c.group(|c| {
      node::print(node.expression(), c);
      c.line();
      token::print(node.is_keyword(), c);
      c.text(" ");
      node::print(node.pattern(), c);
    });
  }
  let recursive_pattern = RecursivePatternSyntax(node.pattern());
  match recursive_pattern.type_() {
    None => c.group(|c| {
      node::print(node.expression(), c);
      c.text(" ");
      token::print(node.is_keyword(), c);
      c.line();
      recursive_pattern::print(recursive_pattern, c);
    }),
    Some(type_) => c.group(|c| {
      c.group(|c| {
        node::print(node.expression(), c);
        c.line();
        token::print(node.is_keyword(), c);
        c.text(" ");
        node::print(type_, c);
      });
      recursive_pattern::print_with_out_type(recursive_pattern, c);
    }),
  }
}
