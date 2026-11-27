//! `TypeParameterList`: `<T, U>` of a declaration.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TypeParameterListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let parameters = node.parameters();
  if parameters.is_empty() {
    return Doc::Null;
  }
  let should_break_more = parameters.len() > 1 || !parameters.get(0).attribute_lists().is_empty();
  let line = if should_break_more { Doc::SOFT_LINE } else { Doc::Null };
  d.group_of([
    token::print(node.less_than_token(), c),
    {
      let printed = separated_syntax_list::print(parameters, type_parameter::print, Doc::LINE, c);
      d.indent_of([line, printed])
    },
    line,
    token::print(node.greater_than_token(), c),
  ])
}
