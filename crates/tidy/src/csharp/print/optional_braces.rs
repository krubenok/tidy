//! `OptionalBraces`: the statement of an `if`, a `for` and the like, which may be a block.

use super::prelude::*;

pub(crate) fn print<'a>(node: StatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  if node.kind() == SyntaxKind::Block {
    return block::print(BlockSyntax(node.0), c);
  }
  let d = c.d;
  let statement = node::print(node.0, c);
  remove_initial_double_hard_line(d.indent_of([Doc::HARD_LINE, statement]))
}
