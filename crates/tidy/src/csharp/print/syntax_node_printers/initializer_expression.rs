//! `InitializerExpression`: `{ 1, 2 }` and `{ A = 1 }`.

use super::super::prelude::*;

pub(crate) fn print_optional_with_line<'a>(
  node: Option<InitializerExpressionSyntax<'a>>,
  c: &mut Context<'a>,
) {
  match node {
    Some(node) => c.concat(|c| {
      c.line();
      print(node, c);
    }),
    None => c.null(),
  }
}

pub(crate) fn print<'a>(node: InitializerExpressionSyntax<'a>, c: &mut Context<'a>) {
  let kind = node.kind();
  let separator = if node.parent().is_some_and(|parent| {
    nodes::is_assignment_expression(parent.kind())
      || (parent.kind() == SyntaxKind::EqualsValueClause
        && !parent.parent().is_some_and(|it| it.kind() == SyntaxKind::PropertyDeclaration))
  }) {
    Doc::LINE
  } else {
    Doc::Null
  };
  let expressions = node.expressions();
  let first_kind = expressions.first().map(|it| it.kind());
  let always_break = (expressions.len() >= 3
    && (kind == SyntaxKind::ObjectInitializerExpression
      || (kind == SyntaxKind::CollectionInitializerExpression
        && first_kind == Some(SyntaxKind::ComplexElementInitializerExpression))))
    || (kind == SyntaxKind::ArrayInitializerExpression
      && first_kind == Some(SyntaxKind::ArrayInitializerExpression));
  let line = if always_break { Doc::HARD_LINE } else { Doc::LINE };
  let in_creation = node.parent().is_some_and(|it| {
    matches!(
      it.kind(),
      SyntaxKind::ObjectCreationExpression
        | SyntaxKind::ArrayCreationExpression
        | SyntaxKind::StackAllocArrayCreationExpression
        | SyntaxKind::ImplicitArrayCreationExpression
        | SyntaxKind::ImplicitObjectCreationExpression
    )
  });
  let result = |c: &mut Context<'a>| {
    c.concat(|c| {
      c.emit(separator);
      token::print(node.open_brace_token(), c);
      if expressions.is_empty() {
        c.text(" ");
      } else {
        c.concat(|c| {
          c.indent(|c| {
            c.emit(line);
            separated_syntax_list::print_with_trailing_comma(
              expressions,
              node::print,
              line,
              c,
              (kind != SyntaxKind::ComplexElementInitializerExpression)
                .then(|| node.close_brace_token()),
            );
          });
          c.emit(line);
        });
      }
      token::print(node.close_brace_token(), c);
    })
  };
  if !in_creation && kind != SyntaxKind::WithInitializerExpression {
    c.group(result)
  } else {
    result(c)
  }
}
