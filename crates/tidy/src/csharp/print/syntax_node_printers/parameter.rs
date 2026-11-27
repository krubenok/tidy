//! `Parameter`: `int x = 1` of a method.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ParameterSyntax<'a>, c: &mut Context<'a>) {
  let has_attribute = !node.attribute_lists().is_empty();
  let print_parameter = |c: &mut Context<'a>| {
    if has_attribute {
      attribute_lists::print(node.0, node.attribute_lists(), c);
      if node.attribute_lists().len() < 2
        && (node.leading_trivia().any_comment()
          || node.parent().is_some_and(|it| {
            it.kind() == SyntaxKind::ParameterList
              && ParameterListSyntax(it).parameters().is_empty()
          }))
      {
        c.text(" ");
      } else {
        c.indent(|c| c.line());
      }
    }
    if !node.modifiers().is_empty() {
      modifiers::print(node.modifiers(), c);
    }
    if let Some(type_) = node.type_() {
      node::print(type_, c);
      if !node.identifier().is_none() {
        c.text(" ");
      }
    }
    token::print(node.identifier(), c);
    if let Some(default) = node.default_() {
      equals_value_clause::print(default, c);
    }
  };
  if has_attribute { c.group(print_parameter) } else { c.concat(print_parameter) }
}
