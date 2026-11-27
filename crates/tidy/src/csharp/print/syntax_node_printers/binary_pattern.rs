//! `BinaryPattern`: `a or b`, `a and b`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BinaryPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let indent = node.parent().is_some_and(|it| {
    matches!(it.kind(), SyntaxKind::Subpattern | SyntaxKind::IsPatternExpression)
  });
  let contents = d.concat([
    node::print(node.left(), c),
    Doc::LINE,
    token::print_with_suffix(node.operator_token(), Doc::Text(" "), c),
    node::print(node.right(), c),
  ]);
  d.indent_if(indent, contents)
}
