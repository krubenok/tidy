//! `ObjectCreationExpression`: `new A(1) { B = 2 }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ObjectCreationExpressionSyntax<'a>, c: &mut Context<'a>) {
  break_parent_if_nested(BaseObjectCreationExpressionSyntax(node.0), c, |c| {
    c.group(|c| {
      token::print_with_suffix(node.new_keyword(), Doc::Text(" "), c);
      node::print(node.type_(), c);
      match node.argument_list() {
        Some(argument_list) => c.group(|c| {
          argument_list_like_syntax::print(
            argument_list.open_paren_token(),
            argument_list.arguments(),
            argument_list.close_paren_token(),
            c,
          )
        }),
        None => c.null(),
      }
      initializer_expression::print_optional_with_line(node.initializer(), c);
    })
  })
}

/// Writes the doc that `print` writes, followed by a break parent when the node is nested in an initializer.
pub(crate) fn break_parent_if_nested<'a>(
  node: BaseObjectCreationExpressionSyntax<'a>,
  c: &mut Context<'a>,
  print: impl FnOnce(&mut Context<'a>),
) {
  let parent = node.parent();
  let parent_initializer = match parent {
    Some(parent) if nodes::is_initializer_expression(parent.kind()) => Some(parent),
    _ => parent.and_then(Node::parent).filter(|it| nodes::is_initializer_expression(it.kind())),
  };
  match (parent_initializer, node.initializer()) {
    (Some(parent), Some(initializer))
      if initializer.expressions().len() > 1
        || InitializerExpressionSyntax(parent).expressions().len() > 1 =>
    {
      c.concat(|c| {
        print(c);
        c.break_parent();
      })
    }
    _ => print(c),
  }
}
