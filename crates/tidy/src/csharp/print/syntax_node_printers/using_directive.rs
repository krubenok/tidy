//! `UsingDirective`: `using System;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: UsingDirectiveSyntax<'a>,
  c: &mut Context<'a>,
  print_extra_lines: bool,
) {
  c.concat(|c| {
    c.emit(if print_extra_lines { extra_new_lines::print(node.0) } else { Doc::Null });
    token::print_with_suffix_without_leading_trivia(node.global_keyword(), Doc::Text(" "), c);
    token::print_with_suffix_without_leading_trivia(node.using_keyword(), Doc::Text(" "), c);
    token::print_with_suffix_without_leading_trivia(node.unsafe_keyword(), Doc::Text(" "), c);
    token::print_with_suffix_without_leading_trivia(node.static_keyword(), Doc::Text(" "), c);
    match node.alias() {
      Some(alias) => name_equals::print(alias, c),
      None => c.null(),
    }
    node::print(node.namespace_or_type(), c);
    token::print(node.semicolon_token(), c);
  })
}
