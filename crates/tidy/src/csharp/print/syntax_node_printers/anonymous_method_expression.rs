//! `AnonymousMethodExpression`: `delegate (int x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AnonymousMethodExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(4);
  docs.push(modifiers::print(node.modifiers(), c));
  docs.push(token::print(node.delegate_keyword(), c));
  if let Some(parameter_list) = node.parameter_list() {
    docs.push(parameter_list::print(parameter_list, c));
  }
  docs.push(block::print(node.block(), c));
  d.concat_vec(docs)
}
