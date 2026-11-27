//! `SwitchSection`: `case 1: x(); break;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchSectionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.concat(|c| {
      for (index, label) in node.labels().iter().enumerate() {
        if index != 0 {
          c.hard_line();
        }
        node::print(label.0, c);
      }
    });
    let statements = node.statements();
    if statements.len() == 1 && statements.get(0).kind() == SyntaxKind::Block {
      block::print(BlockSyntax(statements.get(0).0), c);
    } else {
      let first_is_block = statements.first().is_some_and(|it| it.kind() == SyntaxKind::Block);
      c.indent(|c| {
        c.emit(if first_is_block { Doc::Null } else { Doc::HARD_LINE });
        csharpier_ignore::print_nodes_respecting_range_ignore(statements, Doc::HARD_LINE, c);
      });
    }
  })
}
