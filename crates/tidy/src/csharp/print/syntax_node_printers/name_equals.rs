//! `NameEquals`: `a =` of an attribute argument or an alias.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: NameEqualsSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    node::print(node.name().0, c);
    c.text(" ");
    token::print_with_suffix(node.equals_token(), Doc::Text(" "), c);
  })
}
