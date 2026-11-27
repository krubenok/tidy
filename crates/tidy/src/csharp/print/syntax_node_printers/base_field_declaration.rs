//! `BaseFieldDeclaration`: fields and `event` fields.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BaseFieldDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(5);
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(modifiers::print_sorted(node.modifiers(), c));
  if node.kind() == SyntaxKind::EventFieldDeclaration {
    let event_keyword = EventFieldDeclarationSyntax(node.0).event_keyword();
    docs.push(token::print_with_suffix(event_keyword, Doc::Text(" "), c));
  }
  docs.push(variable_declaration::print(node.declaration(), c));
  docs.push(token::print(node.semicolon_token(), c));
  d.concat_vec(docs)
}
