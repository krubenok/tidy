//! `ImplicitStackAllocArrayCreationExpression`: `stackalloc[] { 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ImplicitStackAllocArrayCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.concat([
    token::print(node.stack_alloc_keyword(), c),
    token::print(node.open_bracket_token(), c),
    token::print_with_suffix(node.close_bracket_token(), Doc::Text(" "), c),
    node::print(node.initializer().0, c),
  ])
}
