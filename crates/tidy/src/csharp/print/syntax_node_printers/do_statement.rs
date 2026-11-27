//! `DoStatement`: `do { } while (x);`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DoStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let is_block = node.statement().kind() == SyntaxKind::Block;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(
      node.do_keyword(),
      if is_block { Doc::Null } else { Doc::Text(" ") },
      c,
    ),
    node::print(node.statement().0, c),
    if is_block { Doc::Text(" ") } else { Doc::HARD_LINE },
    token::print_with_suffix(node.while_keyword(), Doc::Text(" "), c),
    token::print(node.open_paren_token(), c),
    {
      let condition = node::print(node.condition(), c);
      d.group_of([d.indent_of([Doc::SOFT_LINE, condition]), Doc::SOFT_LINE])
    },
    token::print(node.close_paren_token(), c),
    token::print(node.semicolon_token(), c),
  ])
}
