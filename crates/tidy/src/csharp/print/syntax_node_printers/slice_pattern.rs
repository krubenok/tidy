//! `SlicePattern`: `..` or `.. var rest` in a list pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SlicePatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  match node.pattern() {
    None => token::print(node.dot_dot_token(), c),
    Some(pattern) => {
      d.concat([token::print(node.dot_dot_token(), c), Doc::Text(" "), node::print(pattern, c)])
    }
  }
}
