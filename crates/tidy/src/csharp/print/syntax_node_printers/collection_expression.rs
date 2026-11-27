//! `CollectionExpression`: `[1, 2, ..rest]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CollectionExpressionSyntax<'a>, c: &mut Context<'a>) {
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
  let always_break = node.elements().first().is_some_and(|it| {
    it.kind() == SyntaxKind::ExpressionElement
      && ExpressionElementSyntax(it).expression().kind() == SyntaxKind::CollectionExpression
  });
  let has_elements = !node.elements().is_empty();
  let line_if_break = |c: &mut Context<'a>| c.if_break(GroupId::NONE, Context::line, Context::null);
  c.group(|c| {
    c.concat(|c| {
      if no_separator {
        c.null();
      } else {
        line_if_break(c);
      }
      token::print(node.open_bracket_token(), c);
      if has_elements {
        c.indent(|c| {
          if always_break {
            c.hard_line();
          } else {
            line_if_break(c);
          }
          separated_syntax_list::print_with_trailing_comma(
            node.elements(),
            node::print,
            if always_break { Doc::HARD_LINE } else { Doc::LINE },
            c,
            Some(node.close_bracket_token()),
          );
        });
      } else {
        c.null();
      }
      if !has_elements {
        c.null();
      } else if always_break {
        c.hard_line();
      } else {
        line_if_break(c);
      }
      if super::super::syntax_node_extensions::any_comment_or_directive(
        node.close_bracket_token().leading_trivia(),
      ) {
        let trivia = token::print_leading_trivia(node.close_bracket_token(), c);
        c.concat(|c| {
          c.indent(|c| trivia.emit(c));
          c.hard_line();
        });
      } else {
        c.null();
      }
      token::print_without_leading_trivia(node.close_bracket_token(), c);
    })
  })
}
