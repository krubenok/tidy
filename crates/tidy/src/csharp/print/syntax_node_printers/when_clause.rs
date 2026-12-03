//! `WhenClause`: `when x` of a case.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhenClauseSyntax<'a>, c: &mut Context<'a>) {
  let line = if node.parent().is_some_and(|it| {
    it.kind() == SyntaxKind::SwitchExpressionArm
      && SwitchExpressionArmSyntax(it).pattern().kind() == SyntaxKind::DiscardPattern
  }) {
    Doc::Text(" ")
  } else {
    Doc::LINE
  };
  c.group(|c| {
    c.indent(|c| {
      c.emit(line);
      token::print_with_suffix(node.when_keyword(), Doc::Text(" "), c);
      node::print(node.condition(), c);
    })
  })
}
