//! `AnonymousObjectMemberDeclarator`: `A = 1` in `new { A = 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: AnonymousObjectMemberDeclaratorSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(4);
  if let Some(parent) = node.parent()
    && parent.kind() == SyntaxKind::AnonymousObjectCreationExpression
    && AnonymousObjectCreationExpressionSyntax(parent).initializers().first().map(|it| it.0)
      != Some(node.0)
  {
    docs.push(extra_new_lines::print(node.0));
  }
  if let Some(name_equals) = node.name_equals() {
    docs.push(token::print_with_suffix(name_equals.name().identifier(), Doc::Text(" "), c));
    docs.push(token::print_with_suffix(name_equals.equals_token(), Doc::Text(" "), c));
  }
  docs.push(node::print(node.expression(), c));
  d.concat_vec(docs)
}
