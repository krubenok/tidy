//! `ImplicitArrayCreationExpression`: `new[] { 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ImplicitArrayCreationExpressionSyntax<'a>, c: &mut Context<'a>) {
  let mut commas = c.vec(node.commas().len());
  for comma in node.commas().iter() {
    commas.push(token::doc(comma, c));
  }
  c.group(|c| {
    token::print(node.new_keyword(), c);
    token::print(node.open_bracket_token(), c);
    c.concat(|c| c.emit_all(&commas));
    token::print(node.close_bracket_token(), c);
    c.line();
    initializer_expression::print(node.initializer(), c);
  })
}
