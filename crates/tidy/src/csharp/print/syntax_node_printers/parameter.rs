//! `Parameter`: `int x = 1` of a method.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParameterSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let has_attribute = !node.attribute_lists().is_empty();
  let mut docs = d.vec(8);
  if has_attribute {
    docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
    if node.attribute_lists().len() < 2
      && (node.leading_trivia().any_comment()
        || node.parent().is_some_and(|it| {
          it.kind() == SyntaxKind::ParameterList && ParameterListSyntax(it).parameters().is_empty()
        }))
    {
      docs.push(Doc::Text(" "));
    } else {
      docs.push(d.indent(Doc::LINE));
    }
  }
  if !node.modifiers().is_empty() {
    docs.push(modifiers::print(node.modifiers(), c));
  }
  if let Some(type_) = node.type_() {
    docs.push(node::print(type_, c));
    if !node.identifier().is_none() {
      docs.push(Doc::Text(" "));
    }
  }
  docs.push(token::print(node.identifier(), c));
  if let Some(default) = node.default_() {
    docs.push(equals_value_clause::print(default, c));
  }
  if has_attribute { d.group_vec(docs) } else { d.concat_vec(docs) }
}
