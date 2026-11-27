//! `VariableDeclaration`: `int x = 1, y`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: VariableDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let variables = node.variables();
  if variables.len() > 1 {
    let type_ = node::print(node.type_(), c);
    let separator = if node.parent().is_some_and(|it| it.kind() == SyntaxKind::ForStatement) {
      Doc::LINE
    } else {
      Doc::HARD_LINE
    };
    let printed = separated_syntax_list::print(variables, variable_declarator::print, separator, c);
    return d.concat([type_, Doc::Text(" "), d.indent(printed)]);
  }
  let variable = variables.get(0);
  let left_doc = d.concat([
    node::print(node.type_(), c),
    Doc::Text(" "),
    token::print(variable.identifier(), c),
    match variable.argument_list() {
      Some(argument_list) => bracketed_argument_list::print(argument_list, c),
      None => Doc::Null,
    },
  ]);
  match variable.initializer() {
    None => d.group(left_doc),
    Some(initializer) => {
      let left = d.concat([left_doc, Doc::Text(" ")]);
      let equals = token::print(initializer.equals_token(), c);
      right_hand_side::print(node.0, left, equals, initializer.value(), c)
    }
  }
}
