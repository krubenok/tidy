//! `ThrowStatement`: `throw x;`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ThrowStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    // CSharpier prints the expression before the keyword; the keyword prints the same before it.
    c.check_order();
    token::print(node.throw_keyword(), c);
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
