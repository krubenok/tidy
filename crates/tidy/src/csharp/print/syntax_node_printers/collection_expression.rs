//! `CollectionExpression`: `[1, 2, ..rest]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CollectionExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let no_separator = node.parent().is_some_and(|parent| match parent.kind() {
    SyntaxKind::Argument => ArgumentSyntax(parent).name_colon().is_none(),
    SyntaxKind::AttributeArgument
    | SyntaxKind::ArrowExpressionClause
    | SyntaxKind::CastExpression
    | SyntaxKind::ExpressionElement => true,
    kind if nodes::is_initializer_expression(kind) || nodes::is_lambda_expression(kind) => true,
    kind if nodes::is_assignment_expression(kind) => !parent.parent().is_some_and(|it| {
      matches!(it.kind(), SyntaxKind::ObjectCreationExpression | SyntaxKind::ExpressionStatement)
        || nodes::is_initializer_expression(it.kind())
    }),
    SyntaxKind::EqualsValueClause => {
      !parent.parent().is_some_and(|it| it.kind() == SyntaxKind::VariableDeclarator)
    }
    _ => false,
  });
  let separator = if no_separator { Doc::Null } else { d.if_break(Doc::LINE, Doc::Null, None) };
  let always_break = node.elements().first().is_some_and(|it| {
    it.kind() == SyntaxKind::ExpressionElement
      && ExpressionElementSyntax(it).expression().kind() == SyntaxKind::CollectionExpression
  });
  let has_elements = !node.elements().is_empty();
  let result = d.concat([
    separator,
    token::print(node.open_bracket_token(), c),
    if has_elements {
      let first =
        if always_break { Doc::HARD_LINE } else { d.if_break(Doc::LINE, Doc::Null, None) };
      let elements = separated_syntax_list::print_with_trailing_comma(
        node.elements(),
        node::print,
        if always_break { Doc::HARD_LINE } else { Doc::LINE },
        c,
        Some(node.close_bracket_token()),
      );
      d.indent_of([first, elements])
    } else {
      Doc::Null
    },
    if !has_elements {
      Doc::Null
    } else if always_break {
      Doc::HARD_LINE
    } else {
      d.if_break(Doc::LINE, Doc::Null, None)
    },
    if super::super::syntax_node_extensions::any_comment_or_directive(
      node.close_bracket_token().leading_trivia(),
    ) {
      let trivia = token::print_leading_trivia(node.close_bracket_token(), c);
      d.concat([d.indent(trivia), Doc::HARD_LINE])
    } else {
      Doc::Null
    },
    token::print_without_leading_trivia(node.close_bracket_token(), c),
  ]);
  d.group(result)
}
