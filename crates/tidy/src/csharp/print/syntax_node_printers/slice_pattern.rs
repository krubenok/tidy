//! `SlicePattern`: `..` or `.. var rest` in a list pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SlicePatternSyntax<'a>, c: &mut Context<'a>) {
  match node.pattern() {
    None => token::print(node.dot_dot_token(), c),
    Some(pattern) => c.concat(|c| {
      token::print(node.dot_dot_token(), c);
      c.text(" ");
      node::print(pattern, c);
    }),
  }
}
