//! `FileScopedNamespaceDeclaration`: `namespace A;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: FileScopedNamespaceDeclarationSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(16);
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(modifiers::print(node.modifiers(), c));
  docs.push(token::print(node.namespace_keyword(), c));
  docs.push(Doc::Text(" "));
  docs.push(node::print(node.name(), c));
  docs.push(token::print(node.semicolon_token(), c));
  docs.push(Doc::HARD_LINE);
  docs.push(Doc::HARD_LINE);
  namespace_like_printer::print_namespace(BaseNamespaceDeclarationSyntax(node.0), &mut docs, c);
  d.concat_vec(docs)
}
