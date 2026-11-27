//! `GotoStatement`: `goto x;`, `goto case 1;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: GotoStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let expression = match node.expression() {
    Some(expression) => {
      let expression = node::print(expression, c);
      d.concat([Doc::Text(" "), expression])
    }
    None => Doc::Null,
  };
  d.concat([
    extra_new_lines::print(node.0),
    token::print(node.goto_keyword(), c),
    if node.case_or_default_keyword().is_none() { Doc::Null } else { Doc::Text(" ") },
    token::print(node.case_or_default_keyword(), c),
    expression,
    token::print(node.semicolon_token(), c),
  ])
}
