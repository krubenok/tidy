//! `ParenthesizedPattern`: `(a or b)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParenthesizedPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_paren_token(), c),
    {
      let pattern = node::print(node.pattern(), c);
      d.indent_of([Doc::SOFT_LINE, pattern])
    },
    Doc::SOFT_LINE,
    token::print(node.close_paren_token(), c),
  ])
}
