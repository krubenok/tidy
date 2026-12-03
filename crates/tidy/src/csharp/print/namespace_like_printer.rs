//! `NamespaceLikePrinter`: the externs, usings, attributes and members of a compilation unit or a namespace.

use super::members_with_forced_lines::Members;
use super::prelude::*;
use super::syntax_node_extensions::index_of_next_end_of_line;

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

  let mut skip_first_hard_line =
    usings.is_empty() && externs.is_empty() && !is_compilation_unit_with_attributes;
  let first = members.get(0);
  let leading_trivia = first.leading_trivia();
  if is_compilation_unit_with_attributes {
    if first_directive_is_closing(leading_trivia) {
      c.emit(extra_new_lines::print(first.0));
      skip_first_hard_line = true;
      if needs_line_after_closing_directive(leading_trivia) {
        c.state.next_trivia_needs_line = true;
      }
    }
  } else if !usings.is_empty() || !externs.is_empty() {
    c.emit(if leading_trivia.any_directive() {
      extra_new_lines::print(first.0)
    } else {
      Doc::HARD_LINE
    });
  }

  members_with_forced_lines::print(node, Members::List(members), c, skip_first_hard_line);
}

/// `FirstDirectiveIsClosing`: the first directive closes one, an `#elif`, `#else`, `#endif` or `#endregion`.
fn first_directive_is_closing(leading_trivia: TriviaList<'_>) -> bool {
  leading_trivia.iter().find(|it| it.is_directive()).is_some_and(|it| {
    matches!(
      it.kind(),
      SyntaxKind::ElifDirectiveTrivia
        | SyntaxKind::ElseDirectiveTrivia
        | SyntaxKind::EndIfDirectiveTrivia
        | SyntaxKind::EndRegionDirectiveTrivia
    )
  })
}

/// `NeedsLineAfterClosingDirective`: no `#if`, and the last directive is an `#endif` or `#endregion` with no line
/// break after it.
fn needs_line_after_closing_directive(leading_trivia: TriviaList<'_>) -> bool {
  let mut last_directive = None;
  for (index, trivia) in leading_trivia.iter().enumerate() {
    if trivia.kind() == SyntaxKind::IfDirectiveTrivia {
      return false;
    }
    if trivia.is_directive() {
      last_directive = Some(index);
    }
  }
  last_directive.is_some_and(|index| {
    matches!(
      leading_trivia.get(index).kind(),
      SyntaxKind::EndIfDirectiveTrivia | SyntaxKind::EndRegionDirectiveTrivia
    ) && index_of_next_end_of_line(leading_trivia, index).is_none()
  })
}
