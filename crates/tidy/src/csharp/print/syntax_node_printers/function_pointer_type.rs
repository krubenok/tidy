//! `FunctionPointerType`: `delegate* unmanaged[Cdecl]<int, void>`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FunctionPointerTypeSyntax<'a>, c: &mut Context<'a>) {
  let parameter_list = node.parameter_list();
  c.concat(|c| {
    token::print(node.delegate_keyword(), c);
    token::print_with_suffix(node.asterisk_token(), Doc::Text(" "), c);
    match node.calling_convention() {
      Some(calling_convention) => print_calling_convention(calling_convention, c),
      None => c.null(),
    }
    token::print(parameter_list.less_than_token(), c);
    c.indent(|c| {
      c.group(|c| {
        c.soft_line();
        separated_syntax_list::print(parameter_list.parameters(), print_parameter, Doc::LINE, c);
      })
    });
    token::print(parameter_list.greater_than_token(), c);
  })
}

fn print_parameter<'a>(node: FunctionPointerParameterSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print(node.modifiers(), c);
    node::print(node.type_(), c);
  })
}

fn print_calling_convention<'a>(
  node: FunctionPointerCallingConventionSyntax<'a>,
  c: &mut Context<'a>,
) {
  let list = node.0.node_at(1).map(FunctionPointerUnmanagedCallingConventionListSyntax);
  c.concat(|c| {
    token::print(node.managed_or_unmanaged_keyword(), c);
    match list {
      Some(list) => c.concat(|c| {
        token::print(list.open_bracket_token(), c);
        separated_syntax_list::print(
          list.0.separated_at(1).typed::<FunctionPointerUnmanagedCallingConventionSyntax<'a>>(),
          |it: FunctionPointerUnmanagedCallingConventionSyntax<'a>, c: &mut Context<'a>| {
            token::print(it.name(), c)
          },
          Doc::Text(" "),
          c,
        );
        token::print(list.close_bracket_token(), c);
      }),
      None => c.null(),
    }
  })
}
