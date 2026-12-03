//! `Argument`: an argument of a call, with its name and `ref`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArgumentSyntax<'a>, c: &mut Context<'a>) {
  if !has_modifiers(node) {
    node::print(node.expression(), c)
  } else {
    c.concat(|c| {
      print_modifiers(node, c);
      node::print(node.expression(), c);
    })
  }
}

/// Whether `print_modifiers` writes a doc that isn't `Doc.Null`.
fn has_modifiers(node: ArgumentSyntax<'_>) -> bool {
  !node.ref_kind_keyword().is_none() || node.name_colon().is_some()
}

pub(crate) fn print_modifiers<'a>(node: ArgumentSyntax<'a>, c: &mut Context<'a>) {
  let has_ref_kind = !node.ref_kind_keyword().is_none();
  let Some(name_colon) = node.name_colon() else {
    return if has_ref_kind {
      token::print_with_suffix(node.ref_kind_keyword(), Doc::Text(" "), c)
    } else {
      c.null()
    };
  };
  if has_ref_kind {
    c.concat(|c| {
      base_expression_colon::print(BaseExpressionColonSyntax(name_colon.0), c);
      token::print_with_suffix(node.ref_kind_keyword(), Doc::Text(" "), c);
    })
  } else {
    base_expression_colon::print(BaseExpressionColonSyntax(name_colon.0), c)
  }
}
