//! `BaseMethodDeclaration`: methods, constructors, destructors, operators and local functions.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: Node<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let kind = node.kind();
  let mut attribute_lists = None;
  let mut modifiers = None;
  let mut return_type = None;
  let mut explicit_interface_specifier = None;
  let mut type_parameter_list = None;
  let mut constraint_clauses = None;
  let mut parameter_list = None;
  let mut constructor_initializer = None;
  let mut body = None;
  let mut expression_body = None;
  let mut semicolon_token = None;

  if nodes::is_base_method_declaration(kind) {
    let method = BaseMethodDeclarationSyntax(node);
    attribute_lists = Some(method.attribute_lists());
    modifiers = Some(method.modifiers());
    parameter_list = Some(method.parameter_list());
    body = method.body();
    expression_body = method.expression_body();
    match kind {
      SyntaxKind::MethodDeclaration => {
        let method = MethodDeclarationSyntax(node);
        return_type = Some(method.return_type());
        explicit_interface_specifier = method.explicit_interface_specifier();
        type_parameter_list = method.type_parameter_list();
        constraint_clauses = Some(method.constraint_clauses());
      }
      SyntaxKind::ConstructorDeclaration => {
        constructor_initializer = ConstructorDeclarationSyntax(node).initializer();
      }
      _ => {}
    }
    semicolon_token = Some(method.semicolon_token());
  } else if kind == SyntaxKind::LocalFunctionStatement {
    let function = LocalFunctionStatementSyntax(node);
    attribute_lists = Some(function.attribute_lists());
    modifiers = Some(function.modifiers());
    return_type = Some(function.return_type());
    type_parameter_list = function.type_parameter_list();
    parameter_list = Some(function.parameter_list());
    constraint_clauses = Some(function.constraint_clauses());
    body = function.body();
    expression_body = function.expression_body();
    semicolon_token = Some(function.semicolon_token());
  }

  let mut docs = d.vec(8);
  let mut declaration_group = d.vec(12);

  if kind == SyntaxKind::LocalFunctionStatement {
    docs.push(extra_new_lines::print(node));
  }

  if let Some(attribute_lists) = attribute_lists
    && !attribute_lists.is_empty()
  {
    docs.push(attribute_lists::print(node, attribute_lists, c));
    let ignored_from = match modifiers {
      Some(modifiers) if !modifiers.is_empty() => {
        csharpier_ignore::has_ignore_comment_token(modifiers.get(0))
          .then(|| modifiers.get(0).leading_trivia())
      }
      _ => {
        return_type.filter(|it| csharpier_ignore::has_ignore_comment(*it)).map(Node::leading_trivia)
      }
    };
    if let Some(trivia) = ignored_from {
      docs.push(print_method_unformatted_without_attributes(node, attribute_lists, trivia, c));
      return d.group_vec(docs);
    }
  }

  if let Some(modifiers) = modifiers
    && !modifiers.is_empty()
  {
    declaration_group.push(modifiers::print_sorted(modifiers, c));
  }

  if let Some(return_type) = return_type {
    declaration_group.push(node::print(return_type, c));
    declaration_group.push(Doc::Text(" "));
  }

  if let Some(explicit_interface_specifier) = explicit_interface_specifier {
    declaration_group.push(explicit_interface_specifier::print(explicit_interface_specifier, c));
  }

  match kind {
    SyntaxKind::MethodDeclaration => {
      declaration_group.push(token::print(MethodDeclarationSyntax(node).identifier(), c));
    }
    SyntaxKind::DestructorDeclaration => {
      let destructor = DestructorDeclarationSyntax(node);
      let tilde = token::print(destructor.tilde_token(), c);
      let identifier = token::print(destructor.identifier(), c);
      declaration_group.push(d.concat([tilde, identifier]));
    }
    SyntaxKind::ConstructorDeclaration => {
      declaration_group.push(token::print(ConstructorDeclarationSyntax(node).identifier(), c));
    }
    SyntaxKind::LocalFunctionStatement => {
      declaration_group.push(token::print(LocalFunctionStatementSyntax(node).identifier(), c));
    }
    _ => {}
  }

  if kind == SyntaxKind::ConversionOperatorDeclaration {
    let conversion = ConversionOperatorDeclarationSyntax(node);
    declaration_group.push(token::print_with_suffix(
      conversion.implicit_or_explicit_keyword(),
      Doc::Text(" "),
      c,
    ));
    declaration_group.push(token::print_with_suffix(
      conversion.operator_keyword(),
      Doc::Text(" "),
      c,
    ));
    declaration_group.push(token::print_with_suffix(
      conversion.checked_keyword(),
      Doc::Text(" "),
      c,
    ));
    declaration_group.push(node::print(conversion.type_(), c));
  } else if kind == SyntaxKind::OperatorDeclaration {
    let operator = OperatorDeclarationSyntax(node);
    declaration_group.push(node::print(operator.return_type(), c));
    declaration_group.push(Doc::Text(" "));
    declaration_group.push(match operator.explicit_interface_specifier() {
      Some(specifier) => node::print(specifier.0, c),
      None => Doc::Null,
    });
    declaration_group.push(token::print_with_suffix(
      operator.operator_keyword(),
      Doc::Text(" "),
      c,
    ));
    declaration_group.push(token::print_with_suffix(operator.checked_keyword(), Doc::Text(" "), c));
    declaration_group.push(token::print(operator.operator_token(), c));
  }

  if let Some(type_parameter_list) = type_parameter_list
    && !type_parameter_list.parameters().is_empty()
  {
    declaration_group.push(type_parameter_list::print(type_parameter_list, c));
  }

  if let Some(parameter_list) = parameter_list {
    if !parameter_list.parameters().is_empty() {
      declaration_group.push(parameter_list::print(parameter_list, c));
    } else {
      declaration_group.push(token::print(parameter_list.open_paren_token(), c));
      declaration_group.push(token::print(parameter_list.close_paren_token(), c));
    }
    declaration_group.push(d.if_break(Doc::Null, Doc::SOFT_LINE, None));
  }

  if let Some(initializer) = constructor_initializer {
    let colon_token = token::print_with_suffix(initializer.colon_token(), Doc::Text(" "), c);
    let argument_list = argument_list::print(initializer.argument_list(), c);
    let argument_list = d.group(argument_list);
    let keyword = token::print(initializer.this_or_base_keyword(), c);
    declaration_group.push(d.group_of([
      d.indent(Doc::HARD_LINE),
      d.indent(colon_token),
      keyword,
      d.indent(argument_list),
    ]));
  }

  docs.push(d.group_vec(declaration_group));

  if let Some(constraint_clauses) = constraint_clauses {
    docs.push(constraint_clauses::print(constraint_clauses, c));
  }

  if let Some(body) = body {
    docs.push(block::print(body, c));
  } else if let Some(expression_body) = expression_body {
    docs.push(arrow_expression_clause::print(expression_body, c));
  }

  if let Some(semicolon_token) = semicolon_token {
    docs.push(token::print(semicolon_token, c));
  }

  d.group_vec(docs)
}

/// `PrintMethodUnformattedWithoutAttributes`: the method as it is, from the trivia with the ignore comment.
fn print_method_unformatted_without_attributes<'a>(
  node: Node<'a>,
  attribute_lists: SyntaxList<'a, AttributeListSyntax<'a>>,
  trivia: TriviaList<'a>,
  c: &Context<'a>,
) -> Doc<'a> {
  let attribute_start = attribute_lists
    .get(0)
    .leading_trivia()
    .first()
    .map_or(attribute_lists.get(0).full_span_start(), |it| it.span_start());
  let start = trivia.first().map_or(0, |it| it.span_start());
  let text = node.full_text();
  let removed = start.saturating_sub(attribute_start).min(text.len());
  let method_without_attributes = dotnet_trim(&text[removed..]);
  let mut output = String::new();
  csharpier_ignore::replace_line_endings(method_without_attributes, c.line_ending, &mut output);
  Doc::Text(c.d.str(&output))
}
