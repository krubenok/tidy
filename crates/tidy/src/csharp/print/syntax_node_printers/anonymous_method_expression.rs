//! `AnonymousMethodExpression`: `delegate (int x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AnonymousMethodExpressionSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    modifiers::print(node.modifiers(), c);
    token::print(node.delegate_keyword(), c);
    if let Some(parameter_list) = node.parameter_list() {
      parameter_list::print(parameter_list, c);
    }
    block::print(node.block(), c);
  })
}
