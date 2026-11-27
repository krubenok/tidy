//! `BasePropertyDeclaration`: properties, indexers and events with accessors.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BasePropertyDeclarationSyntax<'a>, c: &mut Context<'a>) {
  let explicit_interface_specifier = node.explicit_interface_specifier();
  let mut initializer = None;
  let mut event_keyword = Doc::Null;
  let mut expression_body = None;
  let semicolon_token = match node.kind() {
    SyntaxKind::PropertyDeclaration => {
      let property = PropertyDeclarationSyntax(node.0);
      expression_body = property.expression_body();
      initializer = property.initializer();
      property.semicolon_token()
    }
    SyntaxKind::IndexerDeclaration => {
      let indexer = IndexerDeclarationSyntax(node.0);
      expression_body = indexer.expression_body();
      indexer.semicolon_token()
    }
    _ => {
      let event = EventDeclarationSyntax(node.0);
      event_keyword =
        c.piece(|c| token::print_with_suffix(event.event_keyword(), Doc::Text(" "), c));
      event.semicolon_token()
    }
  };
  c.group(|c| {
    c.concat(|c| {
      attribute_lists::print(node.0, node.attribute_lists(), c);
      modifiers::print_sorted(node.modifiers(), c);
      c.emit(event_keyword);
      node::print(node.type_(), c);
      c.text(" ");
      match explicit_interface_specifier {
        Some(specifier) => explicit_interface_specifier::print(specifier, c),
        None => c.null(),
      }
      match node.kind() {
        SyntaxKind::PropertyDeclaration => {
          token::print(PropertyDeclarationSyntax(node.0).identifier(), c)
        }
        SyntaxKind::IndexerDeclaration => {
          let indexer = IndexerDeclarationSyntax(node.0);
          c.concat(|c| {
            token::print(indexer.this_keyword(), c);
            node::print(indexer.parameter_list().0, c);
          })
        }
        _ => token::print(EventDeclarationSyntax(node.0).identifier(), c),
      }
      contents(node, expression_body, c);
      match initializer {
        Some(initializer) => equals_value_clause::print(initializer, c),
        None => c.null(),
      }
      token::print(semicolon_token, c);
    })
  })
}

fn contents<'a>(
  node: BasePropertyDeclarationSyntax<'a>,
  expression_body: Option<ArrowExpressionClauseSyntax<'a>>,
  c: &mut Context<'a>,
) {
  if let Some(accessor_list) = node.accessor_list() {
    let separator = if accessor_list.accessors().iter().any(|it| {
      it.body().is_some()
        || it.expression_body().is_some()
        || !it.modifiers().is_empty()
        || !it.attribute_lists().is_empty()
    }) {
      Doc::LINE
    } else {
      Doc::Text(" ")
    };
    c.group(|c| {
      c.emit(separator);
      token::print(accessor_list.open_brace_token(), c);
      c.indent(|c| {
        for accessor in accessor_list.accessors().iter() {
          print_accessor_declaration_syntax(accessor, separator, c);
        }
      });
      c.emit(separator);
      token::print(accessor_list.close_brace_token(), c);
    })
  } else if let Some(expression_body) = expression_body {
    arrow_expression_clause::print(expression_body, c)
  } else {
    c.text("")
  }
}

fn print_accessor_declaration_syntax<'a>(
  node: AccessorDeclarationSyntax<'a>,
  separator: Doc<'a>,
  c: &mut Context<'a>,
) {
  let first_has_arguments = node.attribute_lists().first().is_some_and(|list| {
    list
      .attributes()
      .first()
      .and_then(|it| it.argument_list())
      .is_some_and(|it| !it.arguments().is_empty())
  });
  c.concat(|c| {
    if node.attribute_lists().len() > 1
      || node.body().is_some()
      || node.expression_body().is_some()
      || first_has_arguments
    {
      c.hard_line();
    } else {
      c.emit(separator);
    }
    attribute_lists::print(node.0, node.attribute_lists(), c);
    modifiers::print_sorted(node.modifiers(), c);
    token::print(node.keyword(), c);
    if let Some(body) = node.body() {
      block::print(body, c);
    } else if let Some(expression_body) = node.expression_body() {
      arrow_expression_clause::print(expression_body, c);
    }
    token::print(node.semicolon_token(), c);
  })
}
