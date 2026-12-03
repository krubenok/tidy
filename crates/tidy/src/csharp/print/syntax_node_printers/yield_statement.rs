//! `YieldStatement`: `yield return x;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: YieldStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    // CSharpier prints the expression before the keywords; the keywords print the same before it.
    c.check_order();
    token::print_with_suffix(node.yield_keyword(), Doc::Text(" "), c);
    c.check_order();
    token::print(node.return_or_break_keyword(), c);
    match node.expression() {
      Some(expression) => c.concat(|c| {
        c.text(" ");
        node::print(expression, c);
      }),
      None => c.null(),
    }
    token::print(node.semicolon_token(), c);
  })
}
