//! `FunctionPointerType`: `delegate* unmanaged[Cdecl]<int, void>`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FunctionPointerTypeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let parameter_list = node.parameter_list();
  d.concat([
    token::print(node.delegate_keyword(), c),
    token::print_with_suffix(node.asterisk_token(), Doc::Text(" "), c),
    match node.calling_convention() {
      Some(calling_convention) => print_calling_convention(calling_convention, c),
      None => Doc::Null,
    },
    token::print(parameter_list.less_than_token(), c),
    {
      let parameters =
        separated_syntax_list::print(parameter_list.parameters(), print_parameter, Doc::LINE, c);
      d.indent(d.group_of([Doc::SOFT_LINE, parameters]))
    },
    token::print(parameter_list.greater_than_token(), c),
  ])
}

fn print_parameter<'a>(node: FunctionPointerParameterSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    modifiers::print(node.modifiers(), c),
    node::print(node.type_(), c),
  ])
}

fn print_calling_convention<'a>(
  node: FunctionPointerCallingConventionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let keyword = token::print(node.managed_or_unmanaged_keyword(), c);
  let list = node.0.node_at(1).map(FunctionPointerUnmanagedCallingConventionListSyntax);
  d.concat([
    keyword,
    match list {
      Some(list) => d.concat([
        token::print(list.open_bracket_token(), c),
        separated_syntax_list::print(
          list.0.separated_at(1).typed::<FunctionPointerUnmanagedCallingConventionSyntax<'a>>(),
          |it, c| token::print(it.name(), c),
          Doc::Text(" "),
          c,
        ),
        token::print(list.close_bracket_token(), c),
      ]),
      None => Doc::Null,
    },
  ])
}
