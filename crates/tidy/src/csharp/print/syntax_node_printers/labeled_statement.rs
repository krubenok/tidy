//! `LabeledStatement`: `label: x();`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LabeledStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    attribute_lists::print(node.0, node.attribute_lists(), c);
    token::print(node.identifier(), c);
    token::print(node.colon_token(), c);
    let statement = node.statement();
    if statement.kind() == SyntaxKind::Block {
      block::print(BlockSyntax(statement.0), c);
    } else {
      c.hard_line();
      node::print(statement.0, c);
    }
  })
}
