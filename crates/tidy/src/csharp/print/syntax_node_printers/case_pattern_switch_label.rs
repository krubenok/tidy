//! `CasePatternSwitchLabel`: `case int x when x > 0:`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CasePatternSwitchLabelSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(node.keyword(), Doc::Text(" "), c);
    node::print(node.pattern(), c);
    match node.when_clause() {
      Some(when_clause) => when_clause::print(when_clause, c),
      None => c.null(),
    }
    token::print(node.colon_token(), c);
  })
}
