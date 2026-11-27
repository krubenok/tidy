//! `ArgumentListWithTrailingLambda`: arguments that end with a lambda, which can stay on the line of the call.

use super::prelude::*;
use super::syntax_node_extensions::lambda_body;

pub(crate) fn print<'a>(
  arguments: SeparatedList<'a, ArgumentSyntax<'a>>,
  last_lambda: LambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let printed = separated_syntax_list::print(arguments, argument::print, Doc::LINE, c);
  let chop = d.concat([d.indent_of([Doc::SOFT_LINE, printed]), Doc::SOFT_LINE]);

  let body_node = lambda_body(last_lambda.0);
  let (body_is_braced, lambda_head, lambda_body) = match last_lambda.kind() {
    SyntaxKind::SimpleLambdaExpression => {
      let simple_lambda = SimpleLambdaExpressionSyntax(last_lambda.0);
      let braced = body_node.is_some_and(|it| {
        matches!(
          it.kind(),
          SyntaxKind::Block
            | SyntaxKind::ObjectCreationExpression
            | SyntaxKind::AnonymousObjectCreationExpression
        )
      });
      let head = simple_lambda_expression::print_head(simple_lambda, c);
      let body = simple_lambda_expression::print_body(simple_lambda, c);
      (braced, head, body)
    }
    SyntaxKind::ParenthesizedLambdaExpression => {
      let lambda = ParenthesizedLambdaExpressionSyntax(last_lambda.0);
      let braced = lambda.block().is_some();
      let head = parenthesized_lambda_expression::print_head(lambda, c);
      let body = if braced {
        parenthesized_lambda_expression::print_body(lambda, c)
      } else {
        let body = node::print_opt(body_node, c);
        d.indent_of([Doc::LINE, body])
      };
      (braced, head, body)
    }
    _ => return chop,
  };

  let count = arguments.len();
  let mut flat_parts = d.vec((count - 1) * 3 + 2);
  for x in 0..count - 1 {
    flat_parts.push(argument::print(arguments.get(x), c));
    flat_parts.push(token::print(arguments.separator(x), c));
    flat_parts.push(Doc::Text(" "));
  }
  flat_parts.push(argument::print_modifiers(arguments.get(count - 1), c));
  flat_parts.push(lambda_head);

  if flat_parts.iter().any(|it| contains_break(*it)) {
    return chop;
  }

  if !body_is_braced && !token::is_multi_line_raw_string(body_node) && contains_break(lambda_body) {
    let body = node::print_opt(body_node, c);
    let forced_wrap = d.concat([
      d.force_flat(flat_parts),
      d.indent_of([Doc::HARD_LINE, d.group(body)]),
      Doc::HARD_LINE,
    ]);
    return d.concat([d.conditional_group([forced_wrap, forced_wrap, chop]), Doc::BreakParent]);
  }

  let wrap = d.concat([
    d.force_flat(flat_parts),
    lambda_body,
    if body_is_braced { Doc::Null } else { Doc::SOFT_LINE },
  ]);
  d.conditional_group([wrap, wrap, chop])
}
