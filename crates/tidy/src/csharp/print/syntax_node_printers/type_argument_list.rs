//! `TypeArgumentList`: `<int, string>`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeArgumentListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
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
  d.concat([
    token::print(node.less_than_token(), c),
    {
      let printed = separated_syntax_list::print(
        arguments,
        node::print,
        if first_is_omitted { Doc::Null } else { Doc::LINE },
        c,
      );
      d.indent_if(!separator.is_null(), d.concat([separator, printed]))
    },
    separator,
    token::print(node.greater_than_token(), c),
  ])
}
