//! `ArgumentListLike`: arguments in parentheses, of calls, `new` and tuples.

use super::prelude::*;
use super::syntax_node_extensions::{any_comment_or_directive_between, lambda_body};

pub(crate) fn print<'a>(
  open_paren_token: Token<'a>,
  arguments: SeparatedList<'a, ArgumentSyntax<'a>>,
  close_paren_token: Token<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let single = (arguments.len() == 1).then(|| arguments.get(0));
  let args = if let Some(argument) = single
    && argument.expression().kind() == SyntaxKind::SimpleLambdaExpression
    && !argument.expression().leading_trivia().any_comment()
  {
    let simple_lambda = SimpleLambdaExpressionSyntax(argument.expression());
    let group_id = c.group_for("LambdaArguments");
    let modifiers = argument::print_modifiers(argument, c);
    let head = simple_lambda_expression::print_head(simple_lambda, c);
    let head = d.group_with_id(Some(group_id), d.indent_of([Doc::SOFT_LINE, modifiers, head]));
    let body = simple_lambda_expression::print_body(simple_lambda, c);
    let braced = lambda_body(simple_lambda.0).is_some_and(|it| {
      matches!(
        it.kind(),
        SyntaxKind::Block
          | SyntaxKind::ObjectCreationExpression
          | SyntaxKind::AnonymousObjectCreationExpression
      )
    });
    d.concat([
      head,
      d.if_break(d.indent(d.group(body)), body, Some(group_id)),
      if braced { d.if_break(Doc::SOFT_LINE, Doc::Null, Some(group_id)) } else { Doc::SOFT_LINE },
    ])
  } else if let Some(argument) = single
    && argument.expression().kind() == SyntaxKind::ParenthesizedLambdaExpression
    && ParenthesizedLambdaExpressionSyntax(argument.expression())
      .parameter_list()
      .parameters()
      .is_empty()
  {
    let lambda = ParenthesizedLambdaExpressionSyntax(argument.expression());
    let group_id = c.group_for("LambdaArguments");
    let modifiers = argument::print_modifiers(argument, c);
    let head = parenthesized_lambda_expression::print_head(lambda, c);
    let head = d.group_with_id(Some(group_id), d.indent_of([Doc::SOFT_LINE, modifiers, head]));
    let body = parenthesized_lambda_expression::print_body(lambda, c);
    d.concat([
      head,
      d.indent_if_break(body, group_id),
      if lambda.block().is_some() {
        d.if_break(Doc::SOFT_LINE, Doc::Null, Some(group_id))
      } else {
        Doc::SOFT_LINE
      },
    ])
  } else if let Some(argument) = single
    && argument.expression().kind() == SyntaxKind::CollectionExpression
    && argument.name_colon().is_none()
  {
    separated_syntax_list::print(arguments, argument::print, Doc::LINE, c)
  } else if arguments.len() > 1
    && let Some(last) = arguments.last()
    && nodes::is_lambda_expression(last.expression().kind())
    && !arguments
      .iter()
      .take(arguments.len() - 1)
      .any(|it| nodes::is_anonymous_function_expression(it.expression().kind()))
    && !open_paren_token.parent().is_some_and(|parent| {
      any_comment_or_directive_between(
        parent,
        open_paren_token.span_start(),
        LambdaExpressionSyntax(last.expression()).arrow_token().span_start(),
      )
    })
  {
    argument_list_with_trailing_lambda::print(
      arguments,
      LambdaExpressionSyntax(last.expression()),
      c,
    )
  } else if !arguments.is_empty() {
    let printed = separated_syntax_list::print(arguments, argument::print, Doc::LINE, c);
    d.concat([d.indent_of([Doc::SOFT_LINE, printed]), Doc::SOFT_LINE])
  } else {
    Doc::Null
  };
  let open = token::print(open_paren_token, c);
  let close = token::print(close_paren_token, c);
  d.concat([open, args, close])
}
