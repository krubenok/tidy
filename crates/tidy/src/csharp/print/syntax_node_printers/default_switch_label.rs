//! `DefaultSwitchLabel`: `default:`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: DefaultSwitchLabelSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print(node.keyword(), c),
    token::print(node.colon_token(), c),
  ])
}
