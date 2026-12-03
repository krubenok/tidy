//! `TypeArgumentList`: `<int, string>`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeArgumentListSyntax<'a>, c: &mut Context<'a>) {
  let arguments = node.arguments();
  let first_is_omitted =
    arguments.first().is_some_and(|it| it.kind() == SyntaxKind::OmittedTypeArgument);
  let separator = if !first_is_omitted
    && (arguments.len() > 1 || arguments.iter().any(|it| it.kind() == SyntaxKind::GenericName))
  {
    Doc::SOFT_LINE
  } else {
    Doc::Null
  };
  c.concat(|c| {
    token::print(node.less_than_token(), c);
    c.indent_if(!separator.is_null(), |c| {
      c.concat(|c| {
        c.emit(separator);
        separated_syntax_list::print(
          arguments,
          node::print,
          if first_is_omitted { Doc::Null } else { Doc::LINE },
          c,
        );
      })
    });
    c.emit(separator);
    token::print(node.greater_than_token(), c);
  })
}
