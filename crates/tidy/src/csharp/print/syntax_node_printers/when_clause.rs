//! `WhenClause`: `when x` of a case.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: WhenClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let line = if node.parent().is_some_and(|it| {
    it.kind() == SyntaxKind::SwitchExpressionArm
      && SwitchExpressionArmSyntax(it).pattern().kind() == SyntaxKind::DiscardPattern
  }) {
    Doc::Text(" ")
  } else {
    Doc::LINE
  };
  d.group(d.indent_of([
    line,
    token::print_with_suffix(node.when_keyword(), Doc::Text(" "), c),
    node::print(node.condition(), c),
  ]))
}
