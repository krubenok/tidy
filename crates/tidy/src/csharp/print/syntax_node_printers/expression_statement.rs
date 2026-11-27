//! `ExpressionStatement`: `x();`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ExpressionStatementSyntax<'a>, c: &mut Context<'a>) {
  let semicolon_leading_trivia = token::print_leading_trivia(node.semicolon_token(), c);
  let docs = semicolon_leading_trivia.docs;
  // A concat of trivia whose last line moves out of an indent.
  let moved = node.expression().kind() == SyntaxKind::InvocationExpression
    && !semicolon_leading_trivia.always_fits
    && semicolon_leading_trivia.close_brace.is_none()
    && docs.len() > 1
    && docs.last().is_some_and(|it| it.is_hard_line())
    && matches!(docs[0], Doc::LeadingComment(..));
  c.group(|c| {
    c.emit(extra_new_lines::print(node.0));
    node::print(node.expression(), c);
    if moved {
      c.concat(|c| {
        c.indent(|c| c.kept_concat(|c| c.emit_all(&docs[..docs.len() - 1])));
        c.hard_line();
      });
    } else {
      semicolon_leading_trivia.emit(c);
    }
    token::print_without_leading_trivia(node.semicolon_token(), c);
  })
}
