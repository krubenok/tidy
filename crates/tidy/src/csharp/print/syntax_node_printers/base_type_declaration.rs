//! `BaseTypeDeclaration`: classes, structs, interfaces, records, enums, unions and extensions.

use super::super::prelude::*;

use super::super::members_with_forced_lines::Members;
use super::super::syntax_node_extensions::is_type_declaration;

pub(crate) fn print<'a>(node: BaseTypeDeclarationSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let kind = node.kind();
  let mut parameter_list = None;
  let mut type_parameter_list = None;
  let mut constraint_clauses = None;
  let mut record_keyword = None;
  let mut keyword = None;
  let mut members = None;
  let mut semicolon_token = None;
  if is_type_declaration(kind) {
    let declaration = TypeDeclarationSyntax(node.0);
    type_parameter_list = declaration.type_parameter_list();
    constraint_clauses = Some(declaration.constraint_clauses());
    if !declaration.members().is_empty() {
      members = Some(Members::List(declaration.members()));
    }
    match kind {
      SyntaxKind::ClassDeclaration
      | SyntaxKind::StructDeclaration
      | SyntaxKind::UnionDeclaration
      | SyntaxKind::ExtensionBlockDeclaration => {
        keyword = Some(declaration.keyword());
        parameter_list = declaration.parameter_list();
      }
      SyntaxKind::InterfaceDeclaration => keyword = Some(declaration.keyword()),
      SyntaxKind::RecordDeclaration | SyntaxKind::RecordStructDeclaration => {
        let record = RecordDeclarationSyntax(node.0);
        record_keyword = Some(record.keyword());
        keyword = Some(record.class_or_struct_keyword());
        parameter_list = record.parameter_list();
      }
      _ => {}
    }
    semicolon_token = Some(declaration.semicolon_token());
  } else if kind == SyntaxKind::EnumDeclaration {
    let declaration = EnumDeclarationSyntax(node.0);
    if !declaration.members().is_empty() {
      members = Some(Members::Separated(declaration.members()));
    }
    keyword = Some(declaration.enum_keyword());
    semicolon_token = Some(declaration.semicolon_token());
  }

  let mut docs = d.vec(16);
  if !node.attribute_lists().is_empty() {
    docs.push(attribute_lists::print(node.0, node.attribute_lists(), c));
  }
  if !node.modifiers().is_empty() {
    docs.push(modifiers::print_sorted(node.modifiers(), c));
  }
  if let Some(record_keyword) = record_keyword {
    docs.push(token::print_with_suffix(record_keyword, Doc::Text(" "), c));
  }
  if let Some(keyword) = keyword {
    docs.push(if kind == SyntaxKind::ExtensionBlockDeclaration {
      token::print(keyword, c)
    } else {
      token::print_with_suffix(keyword, Doc::Text(" "), c)
    });
  }
  docs.push(token::print(node.identifier(), c));
  if let Some(type_parameter_list) = type_parameter_list {
    docs.push(type_parameter_list::print(type_parameter_list, c));
  }
  if let Some(parameter_list) = parameter_list {
    docs.push(parameter_list::print(parameter_list, c));
  }
  if let Some(base_list) = node.base_list() {
    let types = base_list.types();
    let base_list_doc = d.concat([
      token::print(base_list.colon_token(), c),
      Doc::Text(" "),
      node::print(types.get(0).0, c),
      if types.len() > 1 {
        let separator = token::print(types.separator(0), c);
        let rest = separated_syntax_list::print_from(
          types,
          |it: BaseTypeSyntax<'a>, c: &mut Context<'a>| node::print(it.0, c),
          Doc::LINE,
          c,
          1,
        );
        d.indent_of([separator, Doc::LINE, rest])
      } else {
        Doc::Null
      },
    ]);
    docs.push(d.group(d.indent_of([Doc::LINE, base_list_doc])));
  }
  if let Some(constraint_clauses) = constraint_clauses {
    docs.push(constraint_clauses::print(constraint_clauses, c));
  }
  if let Some(members) = members {
    let printed = members_with_forced_lines::print(node.0, members, c, false);
    let members_content = d.indent_vec(printed);
    remove_initial_double_hard_line(members_content);
    docs.push(Doc::HARD_LINE);
    docs.push(token::print(node.open_brace_token(), c));
    docs.push(members_content);
    docs.push(Doc::HARD_LINE);
    docs.push(token::print(node.close_brace_token(), c));
  } else if !node.open_brace_token().is_none() {
    let separator = if node
      .close_brace_token()
      .leading_trivia()
      .iter()
      .any(|it| !matches!(it.kind(), SyntaxKind::WhitespaceTrivia | SyntaxKind::EndOfLineTrivia))
    {
      Doc::LINE
    } else {
      Doc::Text(" ")
    };
    docs.push(separator);
    docs.push(token::print(node.open_brace_token(), c));
    docs.push(separator);
    docs.push(token::print(node.close_brace_token(), c));
  }
  if let Some(semicolon_token) = semicolon_token {
    docs.push(token::print(semicolon_token, c));
  }
  d.concat_vec(docs)
}
