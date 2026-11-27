//! `IsPatternExpression`: `x is int y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: IsPatternExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  if !node.parent().is_some_and(|it| {
    matches!(
      it.kind(),
      SyntaxKind::IfStatement | SyntaxKind::ParenthesizedExpression | SyntaxKind::EqualsValueClause
    )
  }) {
    let expression = node::print(node.expression(), c);
    let is_keyword = token::print(node.is_keyword(), c);
    let pattern = node::print(node.pattern(), c);
    return d.group_of([expression, d.indent_of([Doc::LINE, is_keyword, Doc::Text(" "), pattern])]);
  }
  if node.pattern().kind() != SyntaxKind::RecursivePattern {
    return d.group_of([
      node::print(node.expression(), c),
      Doc::LINE,
      token::print(node.is_keyword(), c),
      Doc::Text(" "),
      node::print(node.pattern(), c),
    ]);
  }
  let recursive_pattern = RecursivePatternSyntax(node.pattern());
  match recursive_pattern.type_() {
    None => d.group_of([
      node::print(node.expression(), c),
      Doc::Text(" "),
      token::print(node.is_keyword(), c),
      Doc::LINE,
      recursive_pattern::print(recursive_pattern, c),
    ]),
    Some(type_) => d.group_of([
      d.group_of([
        node::print(node.expression(), c),
        Doc::LINE,
        token::print(node.is_keyword(), c),
        Doc::Text(" "),
        node::print(type_, c),
      ]),
      recursive_pattern::print_with_out_type(recursive_pattern, c),
    ]),
  }
}
