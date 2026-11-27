//! `AttributeList`: `[A, B(1)]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AttributeListSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  if node.parent().is_some_and(|it| nodes::is_base_method_declaration(it.kind()))
    && csharpier_ignore::has_ignore_comment(node.0)
  {
    return Doc::Text(csharpier_ignore::print_without_formatting_trimmed(node.0, c));
  }
  let mut docs = d.vec(8);
  if let Some(parent) = node.parent()
    && parent.kind() == SyntaxKind::CompilationUnit
    && CompilationUnitSyntax(parent).attribute_lists().first().map(|it| it.0) != Some(node.0)
  {
    docs.push(extra_new_lines::print(node.0));
  }
  docs.push(token::print(node.open_bracket_token(), c));
  if let Some(target) = node.target() {
    docs.push(token::print(target.identifier(), c));
    docs.push(token::print_with_suffix(target.colon_token(), Doc::Text(" "), c));
  }
  let printed = separated_syntax_list::print(node.attributes(), print_attribute, Doc::LINE, c);
  let many = node.attributes().len() > 1;
  docs.push(if many { d.indent_of([Doc::SOFT_LINE, printed]) } else { printed });
  if many {
    docs.push(Doc::SOFT_LINE);
  }
  docs.push(token::print(node.close_bracket_token(), c));
  d.group_vec(docs)
}

fn print_attribute<'a>(attribute: AttributeSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let name = node::print(attribute.name(), c);
  let Some(argument_list) = attribute.argument_list() else { return name };
  let arguments = argument_list.arguments();
  let single_collection_expression = arguments.len() == 1 && {
    let argument = arguments.get(0);
    argument.expression().kind() == SyntaxKind::CollectionExpression
      && argument.name_colon().is_none()
      && argument.name_equals().is_none()
  };
  let open = token::print(argument_list.open_paren_token(), c);
  let printed = separated_syntax_list::print(arguments, print_argument, Doc::LINE, c);
  d.group_of([
    name,
    open,
    d.indent_if(
      !single_collection_expression,
      d.concat([if single_collection_expression { Doc::Null } else { Doc::SOFT_LINE }, printed]),
    ),
    if single_collection_expression { Doc::Null } else { Doc::SOFT_LINE },
    token::print(argument_list.close_paren_token(), c),
  ])
}

fn print_argument<'a>(argument: AttributeArgumentSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    match argument.name_equals() {
      Some(name_equals) => name_equals::print(name_equals, c),
      None => Doc::Null,
    },
    match argument.name_colon() {
      Some(name_colon) => base_expression_colon::print(BaseExpressionColonSyntax(name_colon.0), c),
      None => Doc::Null,
    },
    node::print(argument.expression(), c),
  ])
}
