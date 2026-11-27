//! `ImplicitArrayCreationExpression`: `new[] { 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ImplicitArrayCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut commas = d.vec(node.commas().len());
  for comma in node.commas().iter() {
    commas.push(token::print(comma, c));
  }
  d.group_of([
    token::print(node.new_keyword(), c),
    token::print(node.open_bracket_token(), c),
    d.concat_vec(commas),
    token::print(node.close_bracket_token(), c),
    Doc::LINE,
    initializer_expression::print(node.initializer(), c),
  ])
}
