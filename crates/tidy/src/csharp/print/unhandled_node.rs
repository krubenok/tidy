//! `UnhandledNode`: a node without a printer, as it is.

use super::prelude::*;

pub(crate) fn print<'a>(node: Node<'a>, _: &mut Context<'a>) -> Doc<'a> {
  // Its full text has its comments and directives, and whitespace to strip.
  Doc::Text(dotnet_trim(node.full_text()))
}
