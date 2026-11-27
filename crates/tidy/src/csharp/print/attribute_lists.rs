//! `AttributeLists`: the attributes of a declaration.

use super::prelude::*;

pub(crate) fn print<'a>(
  node: Node<'a>,
  attribute_lists: SyntaxList<'a, AttributeListSyntax<'a>>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  if attribute_lists.is_empty() {
    return Doc::Null;
  }
  let separator = if matches!(
    node.kind(),
    SyntaxKind::TypeParameter | SyntaxKind::Parameter | SyntaxKind::ParenthesizedLambdaExpression
  ) || nodes::is_accessor_declaration(node.kind())
  {
    Doc::LINE
  } else {
    Doc::HARD_LINE
  };
  let d = c.d;
  let mut printed = d.vec(attribute_lists.len() * 2);
  for (index, list) in attribute_lists.iter().enumerate() {
    if index != 0 {
      printed.push(separator);
    }
    printed.push(attribute_list::print(list, c));
  }
  let printed_lists = d.concat_vec(printed);
  if matches!(node.kind(), SyntaxKind::Parameter | SyntaxKind::TypeParameter) {
    printed_lists
  } else {
    d.concat([printed_lists, separator])
  }
}
