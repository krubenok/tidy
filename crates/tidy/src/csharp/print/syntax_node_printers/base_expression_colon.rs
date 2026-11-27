//! `BaseExpressionColon`: `name:` of an argument, and `a.b:` of a property pattern.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BaseExpressionColonSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let after_colon = if node.parent().is_some_and(|parent| {
    parent.kind() == SyntaxKind::Subpattern && {
      let pattern = SubpatternSyntax(parent).pattern();
      pattern.kind() == SyntaxKind::RecursivePattern
        && RecursivePatternSyntax(pattern).type_().is_none()
    }
  }) {
    Doc::LINE
  } else {
    Doc::Text(" ")
  };
  d.concat([
    node::print_opt(node.0.node_at(0), c),
    token::print_with_suffix(node.colon_token(), after_colon, c),
  ])
}
