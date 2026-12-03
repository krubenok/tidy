//! `ListPattern`: `[1, .., 3]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ListPatternSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    token::print(node.open_bracket_token(), c);
    c.indent(|c| {
      c.soft_line();
      separated_syntax_list::print_with_trailing_comma(
        node.patterns(),
        node::print,
        Doc::LINE,
        c,
        Some(node.close_bracket_token()),
      );
    });
    c.soft_line();
    token::print(node.close_bracket_token(), c);
    if node.designation().is_some() {
      c.text(" ")
    } else {
      c.null()
    }
    node::print_opt(node.designation(), c);
  })
}
