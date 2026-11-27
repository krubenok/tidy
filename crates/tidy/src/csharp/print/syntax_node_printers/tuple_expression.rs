//! `TupleExpression`: `(1, 2)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TupleExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let printed = argument_list_like_syntax::print(
    node.open_paren_token(),
    node.arguments(),
    node.close_paren_token(),
    c,
  );
  c.d.group(printed)
}
