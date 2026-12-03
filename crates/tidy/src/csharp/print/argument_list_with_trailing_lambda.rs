//! `ArgumentListWithTrailingLambda`: arguments that end with a lambda, which can stay on the line of the call.

use super::prelude::*;
use super::syntax_node_extensions::lambda_body;

pub(crate) fn print<'a>(
  arguments: SeparatedList<'a, ArgumentSyntax<'a>>,
  last_lambda: LambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) {
  let chop = c.piece(|c| {
    c.concat(|c| {
      c.indent(|c| {
        c.soft_line();
        separated_syntax_list::print(arguments, argument::print, Doc::LINE, c);
      });
      c.soft_line();
    })
  });

  let body_node = lambda_body(last_lambda.0);
  // The head is in a `ForceFlat`, which may turn its lines into spaces.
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
      let head = c.flat_piece(|c| simple_lambda_expression::print_head(simple_lambda, c));
      let body = c.piece(|c| simple_lambda_expression::print_body(simple_lambda, c));
      (braced, head, body)
    }
    SyntaxKind::ParenthesizedLambdaExpression => {
      let lambda = ParenthesizedLambdaExpressionSyntax(last_lambda.0);
      let braced = lambda.block().is_some();
      let head = c.flat_piece(|c| parenthesized_lambda_expression::print_head(lambda, c));
      let body = c.piece(|c| {
        if braced {
          parenthesized_lambda_expression::print_body(lambda, c)
        } else {
          c.indent(|c| {
            c.line();
            node::print_opt(body_node, c);
          })
        }
      });
      (braced, head, body)
    }
    _ => return c.emit(chop),
  };

  let count = arguments.len();
  let flat_parts = c.flat_piece(|c| {
    for x in 0..count - 1 {
      argument::print(arguments.get(x), c);
      token::print(arguments.separator(x), c);
      c.text(" ");
    }
    argument::print_modifiers(arguments.get(count - 1), c);
    c.emit(lambda_head);
  });

  if c.contains_break(flat_parts) {
    return c.emit(chop);
  }

  if !body_is_braced && !token::is_multi_line_raw_string(body_node) && c.contains_break(lambda_body)
  {
    let body = c.piece(|c| node::print_opt(body_node, c));
    let forced_wrap = c.piece(|c| {
      c.concat(|c| {
        c.force_flat(|c| c.emit(flat_parts));
        c.indent(|c| {
          c.hard_line();
          c.group(|c| c.emit(body));
        });
        c.hard_line();
      })
    });
    return c.concat(|c| {
      c.conditional_group(|c| {
        c.option(|c| c.emit(forced_wrap));
        c.option(|c| c.emit(forced_wrap));
        c.option(|c| c.emit(chop));
      });
      c.break_parent();
    });
  }

  let wrap = c.piece(|c| {
    c.concat(|c| {
      c.force_flat(|c| c.emit(flat_parts));
      c.emit(lambda_body);
      c.emit(if body_is_braced { Doc::Null } else { Doc::SOFT_LINE });
    })
  });
  c.conditional_group(|c| {
    c.option(|c| c.emit(wrap));
    c.option(|c| c.emit(wrap));
    c.option(|c| c.emit(chop));
  })
}
