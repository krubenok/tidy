//! `ArrayRankSpecifier`: `[]`, `[,]` or `[10]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArrayRankSpecifierSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  if node.sizes().iter().all(|it| it.kind() == SyntaxKind::OmittedArraySizeExpression) {
    return d.concat([
      token::print(node.open_bracket_token(), c),
      separated_syntax_list::print(node.sizes(), node::print, Doc::Null, c),
      token::print(node.close_bracket_token(), c),
    ]);
  }
  d.group_of([
    token::print(node.open_bracket_token(), c),
    if !node.sizes().is_empty() {
      let sizes = separated_syntax_list::print(node.sizes(), node::print, Doc::LINE, c);
      d.concat([d.indent_of([Doc::SOFT_LINE, sizes]), Doc::SOFT_LINE])
    } else {
      Doc::Null
    },
    token::print(node.close_bracket_token(), c),
  ])
}
