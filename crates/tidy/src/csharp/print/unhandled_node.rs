//! `UnhandledNode`: a node without a printer, as it is.

use super::prelude::*;

pub(crate) fn print<'a>(node: Node<'a>, c: &mut Context<'a>) {
  // Its full text has its comments and directives, and whitespace to strip.
  c.text(dotnet_trim(node.full_text()))
}
