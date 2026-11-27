//! `CaseSwitchLabel`: `case 1:`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CaseSwitchLabelSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.keyword(), Doc::Text(" "), c),
    d.group(node::print(node.value(), c)),
    token::print(node.colon_token(), c),
  ])
}
