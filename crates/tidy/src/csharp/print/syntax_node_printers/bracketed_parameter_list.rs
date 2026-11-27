//! `BracketedParameterList`: the parameters of an indexer.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BracketedParameterListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  parameter_list::print_with(
    BaseParameterListSyntax(node.0),
    node.open_bracket_token(),
    node.close_bracket_token(),
    c,
  )
}
