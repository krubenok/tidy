//! `NamespaceDeclaration`: `namespace A { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: NamespaceDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut inner_docs = d.vec(16);
  let has_members = !node.members().is_empty();
  let has_using = !node.usings().is_empty();
  let has_externs = !node.externs().is_empty();
  if has_members || has_using || has_externs {
    inner_docs.push(Doc::HARD_LINE);
    namespace_like_printer::print_namespace(
      BaseNamespaceDeclarationSyntax(node.0),
      &mut inner_docs,
      c,
    );
  } else {
    inner_docs.push(Doc::Text(" "));
  }
  remove_initial_double_hard_line_list(&mut inner_docs);
  d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    modifiers::print(node.modifiers(), c),
    token::print(node.namespace_keyword(), c),
    Doc::Text(" "),
    node::print(node.name(), c),
    d.group_of([
      Doc::LINE,
      token::print(node.open_brace_token(), c),
      d.indent_vec(inner_docs),
      if has_members || has_using || has_externs { Doc::HARD_LINE } else { Doc::Null },
      token::print(node.close_brace_token(), c),
      token::print(node.semicolon_token(), c),
    ]),
  ])
}
