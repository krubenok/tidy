//! `CaseSwitchLabel`: `case 1:`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CaseSwitchLabelSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    token::print_with_suffix(node.keyword(), Doc::Text(" "), c);
    c.group(|c| node::print(node.value(), c));
    token::print(node.colon_token(), c);
  })
}
