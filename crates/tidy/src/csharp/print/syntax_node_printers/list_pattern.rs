//! `ListPattern`: `[1, .., 3]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ListPatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    token::print(node.open_bracket_token(), c),
    {
      let patterns = separated_syntax_list::print_with_trailing_comma(
        node.patterns(),
        node::print,
        Doc::LINE,
        c,
        Some(node.close_bracket_token()),
      );
      d.indent_of([Doc::SOFT_LINE, patterns])
    },
    Doc::SOFT_LINE,
    token::print(node.close_bracket_token(), c),
    if node.designation().is_some() { Doc::Text(" ") } else { Doc::Null },
    node::print_opt(node.designation(), c),
  ])
}
