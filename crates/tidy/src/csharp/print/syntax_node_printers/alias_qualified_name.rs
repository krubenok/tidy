//! `AliasQualifiedName`: `global::System`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AliasQualifiedNameSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    node::print(node.alias().0, c),
    token::print(node.colon_colon_token(), c),
    node::print(node.name().0, c),
  ])
}
