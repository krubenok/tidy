//! `SwitchSection`: `case 1: x(); break;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchSectionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(2);
  let labels = node.labels();
  let mut printed = d.vec(labels.len() * 2);
  for (index, label) in labels.iter().enumerate() {
    if index != 0 {
      printed.push(Doc::HARD_LINE);
    }
    printed.push(node::print(label.0, c));
  }
  docs.push(d.concat_vec(printed));
  let statements = node.statements();
  if statements.len() == 1 && statements.get(0).kind() == SyntaxKind::Block {
    docs.push(block::print(BlockSyntax(statements.get(0).0), c));
  } else {
    let printed = csharpier_ignore::print_nodes_respecting_range_ignore(statements, c);
    let mut joined = d.vec(printed.len() * 2);
    for (index, statement) in printed.into_iter().enumerate() {
      if index != 0 {
        joined.push(Doc::HARD_LINE);
      }
      joined.push(statement);
    }
    let first_is_block = statements.first().is_some_and(|it| it.kind() == SyntaxKind::Block);
    docs.push(
      d.indent_of([if first_is_block { Doc::Null } else { Doc::HARD_LINE }, d.concat_vec(joined)]),
    );
  }
  d.concat_vec(docs)
}
