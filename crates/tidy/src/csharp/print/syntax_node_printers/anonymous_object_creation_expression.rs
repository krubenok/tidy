//! `AnonymousObjectCreationExpression`: `new { A = 1 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(
  node: AnonymousObjectCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let always_break = node.initializers().len() >= 3;
  d.group_of([
    token::print_with_suffix(node.new_keyword(), Doc::LINE, c),
    token::print(node.open_brace_token(), c),
    if !node.initializers().is_empty() {
      let separator = if always_break { Doc::HARD_LINE } else { Doc::LINE };
      let initializers = separated_syntax_list::print_with_trailing_comma(
        node.initializers(),
        anonymous_object_member_declarator::print,
        Doc::LINE,
        c,
        Some(node.close_brace_token()),
      );
      d.indent_of([separator, initializers])
    } else {
      Doc::Null
    },
    Doc::LINE,
    token::print(node.close_brace_token(), c),
  ])
}
