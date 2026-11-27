//! `LabeledStatement`: `label: x();`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LabeledStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(6);
  docs.push(extra_new_lines::print(node.0));
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(token::print(node.identifier(), c));
  docs.push(token::print(node.colon_token(), c));
  let statement = node.statement();
  if statement.kind() == SyntaxKind::Block {
    docs.push(block::print(BlockSyntax(statement.0), c));
  } else {
    docs.push(Doc::HARD_LINE);
    docs.push(node::print(statement.0, c));
  }
  d.concat_vec(docs)
}
