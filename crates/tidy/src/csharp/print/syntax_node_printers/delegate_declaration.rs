//! `DelegateDeclaration`: `delegate void D(int x);`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DelegateDeclarationSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print_sorted(node.modifiers(), c);
    token::print_with_suffix(node.delegate_keyword(), Doc::Text(" "), c);
    node::print(node.return_type(), c);
    c.text(" ");
    token::print(node.identifier(), c);
    if let Some(type_parameter_list) = node.type_parameter_list() {
      node::print(type_parameter_list.0, c);
    }
    node::print(node.parameter_list().0, c);
    constraint_clauses::print(node.constraint_clauses(), c);
    token::print(node.semicolon_token(), c);
  })
}
