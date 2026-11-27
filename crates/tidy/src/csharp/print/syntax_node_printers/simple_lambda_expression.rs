//! `SimpleLambdaExpression`: `x => x`.

use super::super::prelude::*;

use super::super::syntax_node_extensions::lambda_body;

pub(crate) fn print<'a>(node: SimpleLambdaExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let head = print_head(node, c);
  let body = print_body(node, c);
  d.group_of([head, body])
}

pub(crate) fn print_head<'a>(
  node: SimpleLambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.concat([
    modifiers::print_sorted(node.modifiers(), c),
    node::print(node.parameter().0, c),
    Doc::Text(" "),
    token::print(node.arrow_token(), c),
  ])
}

pub(crate) fn print_body<'a>(
  node: SimpleLambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let body = lambda_body(node.0);
  match body.map(Node::kind) {
    Some(SyntaxKind::Block) => block::print(BlockSyntax(body.unwrap()), c),
    Some(SyntaxKind::ObjectCreationExpression | SyntaxKind::AnonymousObjectCreationExpression) => {
      let printed = node::print_opt(body, c);
      d.group_of([Doc::Text(" "), printed])
    }
    _ if token::is_multi_line_raw_string(body) => {
      let printed = node::print_opt(body, c);
      d.concat([Doc::Text(" "), printed])
    }
    _ => {
      let printed = node::print_opt(body, c);
      d.indent_of([Doc::LINE, printed])
    }
  }
}
