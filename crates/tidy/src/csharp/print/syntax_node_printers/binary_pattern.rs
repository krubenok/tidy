//! `BinaryPattern`: `a or b`, `a and b`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BinaryPatternSyntax<'a>, c: &mut Context<'a>) {
  let indent = node.parent().is_some_and(|it| {
    matches!(it.kind(), SyntaxKind::Subpattern | SyntaxKind::IsPatternExpression)
  });
  c.indent_if(indent, |c| {
    c.concat(|c| {
      node::print(node.left(), c);
      c.line();
      token::print_with_suffix(node.operator_token(), Doc::Text(" "), c);
      node::print(node.right(), c);
    })
  })
}
