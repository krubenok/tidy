//! `OptionalBraces`: the statement of an `if`, a `for` and the like, which may be a block.

use super::prelude::*;

pub(crate) fn print<'a>(node: StatementSyntax<'a>, c: &mut Context<'a>) {
  if node.kind() == SyntaxKind::Block {
    return block::print(BlockSyntax(node.0), c);
  }
  c.remove_initial_double_hard_line(|c| {
    c.indent(|c| {
      c.hard_line();
      node::print(node.0, c);
    })
  })
}
