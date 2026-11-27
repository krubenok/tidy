//! `Argument`: an argument of a call, with its name and `ref`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ArgumentSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let modifiers = print_modifiers(node, c);
  if modifiers.is_null() {
    node::print(node.expression(), c)
  } else {
    let expression = node::print(node.expression(), c);
    c.d.concat([modifiers, expression])
  }
}

pub(crate) fn print_modifiers<'a>(node: ArgumentSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let has_ref_kind = !node.ref_kind_keyword().is_none();
  let Some(name_colon) = node.name_colon() else {
    return if has_ref_kind {
      token::print_with_suffix(node.ref_kind_keyword(), Doc::Text(" "), c)
    } else {
      Doc::Null
    };
  };
  let name_colon = base_expression_colon::print(BaseExpressionColonSyntax(name_colon.0), c);
  if has_ref_kind {
    let ref_kind = token::print_with_suffix(node.ref_kind_keyword(), Doc::Text(" "), c);
    c.d.concat([name_colon, ref_kind])
  } else {
    name_colon
  }
}
