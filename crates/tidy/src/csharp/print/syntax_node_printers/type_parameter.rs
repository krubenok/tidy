//! `TypeParameter`: `in T` of a generic type.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeParameterSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let has_attribute = !node.attribute_lists().is_empty();
  let group_id = if has_attribute { c.next_group_id("") } else { GroupId::NONE };
  let result = d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    if has_attribute { d.indent_if_break(Doc::LINE, group_id) } else { Doc::Null },
    if node.variance_keyword().is_none() {
      Doc::Null
    } else {
      token::print_with_suffix(node.variance_keyword(), Doc::Text(" "), c)
    },
    token::print(node.identifier(), c),
  ]);
  if has_attribute { d.group_with_id(Some(group_id), result) } else { result }
}
