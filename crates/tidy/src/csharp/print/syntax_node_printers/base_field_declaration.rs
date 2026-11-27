//! `BaseFieldDeclaration`: fields and `event` fields.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BaseFieldDeclarationSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print_sorted(node.modifiers(), c);
    if node.kind() == SyntaxKind::EventFieldDeclaration {
      let event_keyword = EventFieldDeclarationSyntax(node.0).event_keyword();
      token::print_with_suffix(event_keyword, Doc::Text(" "), c);
    }
    variable_declaration::print(node.declaration(), c);
    token::print(node.semicolon_token(), c);
  })
}
