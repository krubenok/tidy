//! `ExpressionStatement`: `x();`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ExpressionStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut semicolon_leading_trivia = token::print_leading_trivia(node.semicolon_token(), c);
  if node.expression().kind() == SyntaxKind::InvocationExpression
    && let Some(concat) = semicolon_leading_trivia.concat_items()
    && concat.len() > 1
    && concat.last().is_some_and(Doc::is_hard_line)
    && matches!(concat.get(0), Doc::LeadingComment(..))
  {
    concat.remove(concat.len() - 1);
    semicolon_leading_trivia = d.concat([d.indent(semicolon_leading_trivia), Doc::HARD_LINE]);
  }
  d.group_of([
    extra_new_lines::print(node.0),
    node::print(node.expression(), c),
    semicolon_leading_trivia,
    token::print_without_leading_trivia(node.semicolon_token(), c),
  ])
}
