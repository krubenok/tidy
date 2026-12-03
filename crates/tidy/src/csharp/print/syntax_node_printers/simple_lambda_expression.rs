//! `SimpleLambdaExpression`: `x => x`.

use super::super::prelude::*;

use super::super::syntax_node_extensions::lambda_body;

pub(crate) fn print<'a>(node: SimpleLambdaExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    print_head(node, c);
    print_body(node, c);
  })
}

pub(crate) fn print_head<'a>(node: SimpleLambdaExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    modifiers::print_sorted(node.modifiers(), c);
    node::print(node.parameter().0, c);
    c.text(" ");
    token::print(node.arrow_token(), c);
  })
}

pub(crate) fn print_body<'a>(node: SimpleLambdaExpressionSyntax<'a>, c: &mut Context<'a>) {
  let body = lambda_body(node.0);
  match body.map(Node::kind) {
    Some(SyntaxKind::Block) => block::print(BlockSyntax(body.unwrap()), c),
    Some(SyntaxKind::ObjectCreationExpression | SyntaxKind::AnonymousObjectCreationExpression) => c
      .group(|c| {
        c.text(" ");
        node::print_opt(body, c);
      }),
    _ if token::is_multi_line_raw_string(body) => c.concat(|c| {
      c.text(" ");
      node::print_opt(body, c);
    }),
    _ => c.indent(|c| {
      c.line();
      node::print_opt(body, c);
    }),
  }
}
