//! `TypeParameter`: `in T` of a generic type.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeParameterSyntax<'a>, c: &mut Context<'a>) {
  let has_attribute = !node.attribute_lists().is_empty();
  let group_id = if has_attribute { c.next_group_id("") } else { GroupId::NONE };
  let result = |c: &mut Context<'a>| {
    c.concat(|c| {
      attribute_lists::print(node.0, node.attribute_lists(), c);
      if has_attribute {
        c.indent_if_break(group_id, Context::line);
      } else {
        c.null();
      }
      if node.variance_keyword().is_none() {
        c.null();
      } else {
        token::print_with_suffix(node.variance_keyword(), Doc::Text(" "), c);
      }
      token::print(node.identifier(), c);
    })
  };
  if has_attribute { c.group_with_id(group_id, result) } else { result(c) }
}
