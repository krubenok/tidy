//! `AttributeLists`: the attributes of a declaration.

use super::prelude::*;

pub(crate) fn print<'a>(
  node: Node<'a>,
  attribute_lists: SyntaxList<'a, AttributeListSyntax<'a>>,
  c: &mut Context<'a>,
) {
  if attribute_lists.is_empty() {
    return c.null();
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
  let printed_lists = |c: &mut Context<'a>| {
    c.concat(|c| {
      for (index, list) in attribute_lists.iter().enumerate() {
        if index != 0 {
          c.emit(separator);
        }
        attribute_list::print(list, c);
      }
    })
  };
  if matches!(node.kind(), SyntaxKind::Parameter | SyntaxKind::TypeParameter) {
    printed_lists(c)
  } else {
    c.concat(|c| {
      printed_lists(c);
      c.emit(separator);
    })
  }
}
