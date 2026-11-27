//! `TupleType`: `(int, string)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TupleTypeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_paren_token(), c),
    {
      let elements =
        separated_syntax_list::print(node.elements(), tuple_element::print, Doc::LINE, c);
      d.indent_of([Doc::SOFT_LINE, elements])
    },
    Doc::SOFT_LINE,
    token::print(node.close_paren_token(), c),
  ])
}
