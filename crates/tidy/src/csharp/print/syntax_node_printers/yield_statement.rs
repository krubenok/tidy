//! `YieldStatement`: `yield return x;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: YieldStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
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
    token::print_with_suffix(node.yield_keyword(), Doc::Text(" "), c),
    token::print(node.return_or_break_keyword(), c),
    expression,
    token::print(node.semicolon_token(), c),
  ])
}
