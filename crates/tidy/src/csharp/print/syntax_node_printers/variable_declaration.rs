//! `VariableDeclaration`: `int x = 1, y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: VariableDeclarationSyntax<'a>, c: &mut Context<'a>) {
  let variables = node.variables();
  if variables.len() > 1 {
    return c.concat(|c| {
      node::print(node.type_(), c);
      let separator = if node.parent().is_some_and(|it| it.kind() == SyntaxKind::ForStatement) {
        Doc::LINE
      } else {
        Doc::HARD_LINE
      };
      c.text(" ");
      c.indent(|c| {
        separated_syntax_list::print(variables, variable_declarator::print, separator, c)
      });
    });
  }
  let variable = variables.get(0);
  let left_doc = |c: &mut Context<'a>| {
    c.concat(|c| {
      node::print(node.type_(), c);
      c.text(" ");
      token::print(variable.identifier(), c);
      match variable.argument_list() {
        Some(argument_list) => bracketed_argument_list::print(argument_list, c),
        None => c.null(),
      }
    })
  };
  match variable.initializer() {
    None => c.group(left_doc),
    Some(initializer) => right_hand_side::print(
      node.0,
      |c| {
        c.concat(|c| {
          left_doc(c);
          c.text(" ");
        })
      },
      |c| token::print(initializer.equals_token(), c),
      initializer.value(),
      c,
    ),
  }
}
