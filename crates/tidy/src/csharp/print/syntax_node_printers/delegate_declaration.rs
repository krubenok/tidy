//! `DelegateDeclaration`: `delegate void D(int x);`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DelegateDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(10);
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(modifiers::print_sorted(node.modifiers(), c));
  docs.push(token::print_with_suffix(node.delegate_keyword(), Doc::Text(" "), c));
  docs.push(node::print(node.return_type(), c));
  docs.push(Doc::Text(" "));
  docs.push(token::print(node.identifier(), c));
  if let Some(type_parameter_list) = node.type_parameter_list() {
    docs.push(node::print(type_parameter_list.0, c));
  }
  docs.push(node::print(node.parameter_list().0, c));
  docs.push(constraint_clauses::print(node.constraint_clauses(), c));
  docs.push(token::print(node.semicolon_token(), c));
  d.concat_vec(docs)
}
