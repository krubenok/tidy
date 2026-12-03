//! `AttributeList`: `[A, B(1)]`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: AttributeListSyntax<'a>, c: &mut Context<'a>) {
  if node.parent().is_some_and(|it| nodes::is_base_method_declaration(it.kind()))
    && csharpier_ignore::has_ignore_comment(node.0)
  {
    let text = csharpier_ignore::print_without_formatting_trimmed(node.0, c);
    return c.text(text);
  }
  c.group(|c| {
    if let Some(parent) = node.parent()
      && parent.kind() == SyntaxKind::CompilationUnit
      && CompilationUnitSyntax(parent).attribute_lists().first().map(|it| it.0) != Some(node.0)
    {
      c.emit(extra_new_lines::print(node.0));
    }
    token::print(node.open_bracket_token(), c);
    if let Some(target) = node.target() {
      token::print(target.identifier(), c);
      token::print_with_suffix(target.colon_token(), Doc::Text(" "), c);
    }
    let many = node.attributes().len() > 1;
    c.indent_if(many, |c| {
      if many {
        c.concat(|c| {
          c.soft_line();
          separated_syntax_list::print(node.attributes(), print_attribute, Doc::LINE, c);
        })
      } else {
        separated_syntax_list::print(node.attributes(), print_attribute, Doc::LINE, c)
      }
    });
    if many {
      c.soft_line();
    }
    token::print(node.close_bracket_token(), c);
  })
}

fn print_attribute<'a>(attribute: AttributeSyntax<'a>, c: &mut Context<'a>) {
  let Some(argument_list) = attribute.argument_list() else {
    return node::print(attribute.name(), c);
  };
  let arguments = argument_list.arguments();
  let single_collection_expression = arguments.len() == 1 && {
    let argument = arguments.get(0);
    argument.expression().kind() == SyntaxKind::CollectionExpression
      && argument.name_colon().is_none()
      && argument.name_equals().is_none()
  };
  c.group(|c| {
    node::print(attribute.name(), c);
    token::print(argument_list.open_paren_token(), c);
    c.indent_if(!single_collection_expression, |c| {
      c.concat(|c| {
        c.emit(if single_collection_expression { Doc::Null } else { Doc::SOFT_LINE });
        separated_syntax_list::print(arguments, print_argument, Doc::LINE, c);
      })
    });
    c.emit(if single_collection_expression { Doc::Null } else { Doc::SOFT_LINE });
    token::print(argument_list.close_paren_token(), c);
  })
}

fn print_argument<'a>(argument: AttributeArgumentSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    match argument.name_equals() {
      Some(name_equals) => name_equals::print(name_equals, c),
      None => c.null(),
    }
    match argument.name_colon() {
      Some(name_colon) => base_expression_colon::print(BaseExpressionColonSyntax(name_colon.0), c),
      None => c.null(),
    }
    node::print(argument.expression(), c);
  })
}
