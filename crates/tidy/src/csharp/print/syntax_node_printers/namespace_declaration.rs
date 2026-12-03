//! `NamespaceDeclaration`: `namespace A { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: NamespaceDeclarationSyntax<'a>, c: &mut Context<'a>) {
  let has_members = !node.members().is_empty();
  let has_using = !node.usings().is_empty();
  let has_externs = !node.externs().is_empty();
  // CSharpier prints the members first; the rest prints the same after them.
  c.check_order();
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print(node.modifiers(), c);
    token::print(node.namespace_keyword(), c);
    c.text(" ");
    node::print(node.name(), c);
    c.group(|c| {
      c.line();
      token::print(node.open_brace_token(), c);
      c.indent(|c| {
        c.remove_initial_double_hard_line_list(|c| {
          if has_members || has_using || has_externs {
            c.hard_line();
            namespace_like_printer::print_namespace(BaseNamespaceDeclarationSyntax(node.0), c);
          } else {
            c.text(" ");
          }
        })
      });
      c.check_order();
      c.emit(if has_members || has_using || has_externs { Doc::HARD_LINE } else { Doc::Null });
      token::print(node.close_brace_token(), c);
      token::print(node.semicolon_token(), c);
    })
  })
}
