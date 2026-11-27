//! `ContinueStatement`: `continue;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ContinueStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let has_name = node.name().is_some();
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(
      node.continue_keyword(),
      if has_name { Doc::Text(" ") } else { Doc::Null },
      c,
    ),
    node::print_opt(node.name().map(|it| it.0), c),
    token::print(node.semicolon_token(), c),
  ])
}
