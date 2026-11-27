//! `FileScopedNamespaceDeclaration`: `namespace A;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FileScopedNamespaceDeclarationSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print(node.modifiers(), c);
    token::print(node.namespace_keyword(), c);
    c.text(" ");
    node::print(node.name(), c);
    token::print(node.semicolon_token(), c);
    c.hard_line();
    c.hard_line();
    namespace_like_printer::print_namespace(BaseNamespaceDeclarationSyntax(node.0), c);
  })
}
