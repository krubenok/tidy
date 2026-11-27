//! `ExplicitInterfaceSpecifier`: `IFoo.` of `void IFoo.Bar()`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: ExplicitInterfaceSpecifierSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  d.concat([node::print(node.name(), c), token::print(node.dot_token(), c)])
}
