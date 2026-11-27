//! `NamespaceLikePrinter`: the externs, usings, attributes and members of a compilation unit or a namespace.

use super::members_with_forced_lines::Members;
use super::prelude::*;

/// Writes the docs of a namespace, each a doc of the list around them.
pub(crate) fn print_namespace<'a>(node: BaseNamespaceDeclarationSyntax<'a>, c: &mut Context<'a>) {
  print(node.0, node.externs(), node.usings(), node.members(), c);
}

/// Writes the docs of a compilation unit, each a doc of the list around them.
pub(crate) fn print_compilation_unit<'a>(node: CompilationUnitSyntax<'a>, c: &mut Context<'a>) {
  print(node.0, node.externs(), node.usings(), node.members(), c);
}

fn print<'a>(
  node: Node<'a>,
  externs: SyntaxList<'a, ExternAliasDirectiveSyntax<'a>>,
  usings: SyntaxList<'a, UsingDirectiveSyntax<'a>>,
  members: SyntaxList<'a, MemberDeclarationSyntax<'a>>,
  c: &mut Context<'a>,
) {
  if !externs.is_empty() {
    c.concat(|c| {
      for (index, extern_alias) in externs.iter().enumerate() {
        if index != 0 {
          c.hard_line();
        }
        extern_alias_directive::print(extern_alias, c, index != 0);
      }
    });
  }

  if !usings.is_empty() {
    if !externs.is_empty() {
      c.hard_line();
    }
    using_directives::print_with_sorting(usings, c, !externs.is_empty());
  }

  let attribute_lists = (node.kind() == SyntaxKind::CompilationUnit)
    .then(|| CompilationUnitSyntax(node).attribute_lists())
    .filter(|it| !it.is_empty());
  let is_compilation_unit_with_attributes = attribute_lists.is_some();
  if let Some(attribute_lists) = attribute_lists {
    if !externs.is_empty() || !usings.is_empty() {
      let first = attribute_lists.get(0);
      c.emit(if first.leading_trivia().any_directive() {
        extra_new_lines::print(first.0)
      } else {
        Doc::HARD_LINE
      });
    }
    c.hard_line();
    attribute_lists::print(node, attribute_lists, c);
  }

  if members.is_empty() {
    return;
  }

  if !usings.is_empty() || !externs.is_empty() {
    let first = members.get(0);
    let mut directives = first.leading_trivia().iter().filter(|it| it.is_directive()).peekable();
    if directives.peek().is_some() {
      let all_end_if = directives.all(|it| it.kind() == SyntaxKind::EndIfDirectiveTrivia);
      if (!is_compilation_unit_with_attributes && all_end_if) || !all_end_if {
        c.emit(extra_new_lines::print(first.0));
      }
    } else if !is_compilation_unit_with_attributes {
      c.hard_line();
    }
  }

  members_with_forced_lines::print(
    node,
    Members::List(members),
    c,
    usings.is_empty() && externs.is_empty() && !is_compilation_unit_with_attributes,
  );
}
