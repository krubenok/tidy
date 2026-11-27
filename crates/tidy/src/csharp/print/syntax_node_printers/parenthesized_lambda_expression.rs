//! `ParenthesizedLambdaExpression`: `(x, y) => x`.

use super::super::prelude::*;

use super::super::syntax_node_extensions::lambda_body;

pub(crate) fn print<'a>(
  node: ParenthesizedLambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let head = print_head(node, c);
  let body = print_body(node, c);
  d.concat([head, body])
}

pub(crate) fn print_head<'a>(
  node: ParenthesizedLambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    modifiers::print_sorted(node.modifiers(), c),
    match node.return_type() {
      Some(return_type) => {
        let return_type = node::print(return_type, c);
        d.concat([return_type, Doc::Text(" ")])
      }
      None => Doc::Null,
    },
    parameter_list::print(node.parameter_list(), c),
    Doc::Text(" "),
    token::print(node.arrow_token(), c),
  ])
}

pub(crate) fn print_body<'a>(
  node: ParenthesizedLambdaExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  if let Some(block) = node.block() {
    let printed = block::print(block, c);
    return d.concat([
      if block.statements().is_empty() { Doc::Text(" ") } else { Doc::HARD_LINE },
      printed,
    ]);
  }
  let body_node = lambda_body(node.0);
  let body = node::print_opt(body_node, c);
  if token::is_multi_line_raw_string(body_node) {
    return d.concat([Doc::Text(" "), body]);
  }
  if node.parameter_list().parameters().is_empty()
    && node.parent().and_then(Node::parent).is_some_and(|it| {
      it.kind() == SyntaxKind::ArgumentList && ArgumentListSyntax(it).arguments().len() == 1
    })
  {
    return d.if_break(
      d.indent_of([Doc::LINE, body]),
      d.group(d.indent_of([Doc::LINE, body])),
      None,
    );
  }
  d.group(d.indent_of([Doc::LINE, body]))
}
