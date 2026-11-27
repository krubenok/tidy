//! `ArrayRankSpecifier`: `[]`, `[,]` or `[10]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrayRankSpecifierSyntax<'a>, c: &mut Context<'a>) {
  if node.sizes().iter().all(|it| it.kind() == SyntaxKind::OmittedArraySizeExpression) {
    return c.concat(|c| {
      token::print(node.open_bracket_token(), c);
      separated_syntax_list::print(node.sizes(), node::print, Doc::Null, c);
      token::print(node.close_bracket_token(), c);
    });
  }
  c.group(|c| {
    token::print(node.open_bracket_token(), c);
    if !node.sizes().is_empty() {
      c.concat(|c| {
        c.indent(|c| {
          c.soft_line();
          separated_syntax_list::print(node.sizes(), node::print, Doc::LINE, c);
        });
        c.soft_line();
      });
    } else {
      c.null();
    }
    token::print(node.close_bracket_token(), c);
  })
}
