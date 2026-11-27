//! `BasePropertyDeclaration`: properties, indexers and events with accessors.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BasePropertyDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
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
      event_keyword = token::print_with_suffix(event.event_keyword(), Doc::Text(" "), c);
      event.semicolon_token()
    }
  };
  let contents = d.concat([
    attribute_lists::print(node.0, node.attribute_lists(), c),
    modifiers::print_sorted(node.modifiers(), c),
    event_keyword,
    node::print(node.type_(), c),
    Doc::Text(" "),
    match explicit_interface_specifier {
      Some(specifier) => explicit_interface_specifier::print(specifier, c),
      None => Doc::Null,
    },
    match node.kind() {
      SyntaxKind::PropertyDeclaration => {
        token::print(PropertyDeclarationSyntax(node.0).identifier(), c)
      }
      SyntaxKind::IndexerDeclaration => {
        let indexer = IndexerDeclarationSyntax(node.0);
        d.concat([
          token::print(indexer.this_keyword(), c),
          node::print(indexer.parameter_list().0, c),
        ])
      }
      _ => token::print(EventDeclarationSyntax(node.0).identifier(), c),
    },
    contents(node, expression_body, c),
    match initializer {
      Some(initializer) => equals_value_clause::print(initializer, c),
      None => Doc::Null,
    },
    token::print(semicolon_token, c),
  ]);
  d.group(contents)
}

fn contents<'a>(
  node: BasePropertyDeclarationSyntax<'a>,
  expression_body: Option<ArrowExpressionClauseSyntax<'a>>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut contents = Doc::Text("");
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
    let open = token::print(accessor_list.open_brace_token(), c);
    let mut accessors = d.vec(accessor_list.accessors().len());
    for accessor in accessor_list.accessors().iter() {
      accessors.push(print_accessor_declaration_syntax(accessor, separator, c));
    }
    contents = d.group(d.concat([
      separator,
      open,
      d.indent_vec(accessors),
      separator,
      token::print(accessor_list.close_brace_token(), c),
    ]));
  } else if let Some(expression_body) = expression_body {
    contents = arrow_expression_clause::print(expression_body, c);
  }
  contents
}

fn print_accessor_declaration_syntax<'a>(
  node: AccessorDeclarationSyntax<'a>,
  separator: Doc<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(6);
  let first_has_arguments = node.attribute_lists().first().is_some_and(|list| {
    list
      .attributes()
      .first()
      .and_then(|it| it.argument_list())
      .is_some_and(|it| !it.arguments().is_empty())
  });
  if node.attribute_lists().len() > 1
    || node.body().is_some()
    || node.expression_body().is_some()
    || first_has_arguments
  {
    docs.push(Doc::HARD_LINE);
  } else {
    docs.push(separator);
  }
  docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  docs.push(modifiers::print_sorted(node.modifiers(), c));
  docs.push(token::print(node.keyword(), c));
  if let Some(body) = node.body() {
    docs.push(block::print(body, c));
  } else if let Some(expression_body) = node.expression_body() {
    docs.push(arrow_expression_clause::print(expression_body, c));
  }
  docs.push(token::print(node.semicolon_token(), c));
  d.concat_vec(docs)
}
