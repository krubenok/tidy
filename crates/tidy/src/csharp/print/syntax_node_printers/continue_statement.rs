//! `ContinueStatement`: `continue;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ContinueStatementSyntax<'a>, c: &mut Context<'a>) {
  let has_name = node.name().is_some();
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(
      node.continue_keyword(),
      if has_name { Doc::Text(" ") } else { Doc::Null },
      c,
    );
    node::print_opt(node.name().map(|it| it.0), c);
    token::print(node.semicolon_token(), c);
  })
}
