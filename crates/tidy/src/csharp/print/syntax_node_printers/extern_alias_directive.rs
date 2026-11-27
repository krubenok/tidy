//! `ExternAliasDirective`: `extern alias X;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ExternAliasDirectiveSyntax<'a>,
  c: &mut Context<'a>,
  print_extra_lines: bool,
) -> Doc<'a> {
  let d = c.d;
  d.concat([
    if print_extra_lines { extra_new_lines::print(node.0) } else { Doc::Null },
    token::print_with_suffix(node.extern_keyword(), Doc::Text(" "), c),
    token::print_with_suffix(node.alias_keyword(), Doc::Text(" "), c),
    token::print(node.identifier(), c),
    token::print(node.semicolon_token(), c),
  ])
}
