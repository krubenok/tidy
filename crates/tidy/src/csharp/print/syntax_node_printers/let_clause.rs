//! `LetClause`: `let x = y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: LetClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    extra_new_lines::print(node.0),
    token::print_with_suffix(node.let_keyword(), Doc::Text(" "), c),
    token::print_with_suffix(node.identifier(), Doc::Text(" "), c),
    token::print_with_suffix(node.equals_token(), Doc::Text(" "), c),
    node::print(node.expression(), c),
  ])
}
