//! `MembersWithForcedLines`: the members of a type or namespace, with blank lines between some of them.

use super::prelude::*;
use super::syntax_node_extensions::{first_comment, index_of_next_end_of_line};

/// The members: a list of members, or the separated members of an enum.
#[derive(Clone, Copy)]
pub(crate) enum Members<'a> {
  List(SyntaxList<'a, MemberDeclarationSyntax<'a>>),
  Separated(SeparatedList<'a, EnumMemberDeclarationSyntax<'a>>),
}

impl<'a> Members<'a> {
  fn len(self) -> usize {
    match self {
      Members::List(list) => list.len(),
      Members::Separated(list) => list.len(),
    }
  }

  fn get(self, index: usize) -> Node<'a> {
    match self {
      Members::List(list) => list.get(index).0,
      Members::Separated(list) => list.get(index).0,
    }
  }
}

/// Writes the docs of the members, each a doc of the list around them.
pub(crate) fn print<'a>(
  node: Node<'a>,
  members: Members<'a>,
  c: &mut Context<'a>,
  skip_first_hard_line: bool,
) {
  let count = members.len();
  if !skip_first_hard_line {
    c.hard_line();
  }
  let mut unformatted_code: Option<String> = None;
  let mut print_unformatted = false;
  let mut last_member_forced_blank_line = false;
  for member_index in 0..count {
    let mut skip_adding_line_because_ignore_ended = false;
    let member = members.get(member_index);
    let leading_trivia = member.leading_trivia();

    if c.ignores
      && token::has_leading_comment_matching(leading_trivia, csharpier_ignore::is_ignore_end)
    {
      skip_adding_line_because_ignore_ended = true;
      c.text(dotnet_trim(unformatted_code.as_deref().unwrap_or_default()));
      if let Some(code) = &mut unformatted_code {
        code.clear();
      }
      print_unformatted = false;
    } else if c.ignores
      && token::has_leading_comment_matching(leading_trivia, csharpier_ignore::is_ignore_start)
    {
      if !print_unformatted && member_index > 0 {
        c.hard_line();
        c.emit(extra_new_lines::print(member));
      }
      print_unformatted = true;
    }

    if print_unformatted {
      csharpier_ignore::print_without_formatting(
        member,
        c,
        unformatted_code.get_or_insert_with(String::new),
      );
      continue;
    }

    let member_kind = member.kind();
    let mut blank_line_is_forced = (member_kind == SyntaxKind::MethodDeclaration
      && node.kind() != SyntaxKind::InterfaceDeclaration)
      || matches!(
        member_kind,
        SyntaxKind::ClassDeclaration
          | SyntaxKind::ConstructorDeclaration
          | SyntaxKind::ConversionOperatorDeclaration
          | SyntaxKind::DestructorDeclaration
          | SyntaxKind::EnumDeclaration
          | SyntaxKind::FileScopedNamespaceDeclaration
          | SyntaxKind::InterfaceDeclaration
          | SyntaxKind::NamespaceDeclaration
          | SyntaxKind::OperatorDeclaration
          | SyntaxKind::RecordDeclaration
          | SyntaxKind::RecordStructDeclaration
          | SyntaxKind::StructDeclaration
      );

    if member_kind == SyntaxKind::MethodDeclaration
      && node.kind() == SyntaxKind::ClassDeclaration
      && ClassDeclarationSyntax(node).modifiers().any(SyntaxKind::AbstractKeyword)
      && MethodDeclarationSyntax(member).modifiers().any(SyntaxKind::AbstractKeyword)
    {
      blank_line_is_forced = false;
    }

    if member_index == 0 {
      last_member_forced_blank_line = blank_line_is_forced;
      node::print(member, c);
      let separator = separator_if_needed(node, members, member_index, c);
      if !separator.is_null() {
        c.emit(separator);
      }
      continue;
    }

    let mut add_blank_line = blank_line_is_forced || last_member_forced_blank_line;

    let mut trivia_contains_comment_or_new_line = false;
    let mut print_extra_new_lines = false;
    let mut trivia_contains_end_if_or_region = false;
    let mut trivia_contains_if_directive = false;
    let mut trivia_contains_elif_directive = false;
    let mut trivia_contains_else_directive = false;
    let mut trivia_contains_end_of_line = false;
    let mut line_follows_end_if = false;

    for trivia_index in 0..leading_trivia.len() {
      let kind = leading_trivia.get(trivia_index).kind();
      if kind == SyntaxKind::EndOfLineTrivia || is_comment(kind) {
        trivia_contains_comment_or_new_line = true;
      } else if matches!(
        kind,
        SyntaxKind::PragmaWarningDirectiveTrivia
          | SyntaxKind::PragmaChecksumDirectiveTrivia
          | SyntaxKind::IfDirectiveTrivia
          | SyntaxKind::EndRegionDirectiveTrivia
      ) {
        print_extra_new_lines = true;
      } else if kind == SyntaxKind::EndIfDirectiveTrivia {
        trivia_contains_end_if_or_region = true;
      }

      if kind == SyntaxKind::EndIfDirectiveTrivia {
        line_follows_end_if = index_of_next_end_of_line(leading_trivia, trivia_index).is_some();
      }

      match kind {
        SyntaxKind::IfDirectiveTrivia => trivia_contains_if_directive = true,
        SyntaxKind::ElifDirectiveTrivia => trivia_contains_elif_directive = true,
        SyntaxKind::ElseDirectiveTrivia => trivia_contains_else_directive = true,
        SyntaxKind::EndOfLineTrivia => trivia_contains_end_of_line = true,
        _ => {}
      }
    }

    if !add_blank_line {
      add_blank_line = !MemberDeclarationSyntax(member).attribute_lists().is_empty()
        || trivia_contains_comment_or_new_line;
    }

    if print_extra_new_lines {
      c.emit(extra_new_lines::print(member));
    } else if add_blank_line
      && !trivia_contains_end_if_or_region
      && !skip_adding_line_because_ignore_ended
    {
      c.hard_line();
    }

    // A line after directives but before the comments of a member. `Token` prints the directives.
    if add_blank_line
      && ((!trivia_contains_end_if_or_region
        && trivia_contains_if_directive
        && !trivia_contains_end_of_line)
        || (trivia_contains_end_if_or_region
          && !trivia_contains_if_directive
          && !trivia_contains_elif_directive
          && !trivia_contains_else_directive
          && !line_follows_end_if
          && !print_extra_new_lines))
    {
      c.state.next_trivia_needs_line = true;
    }

    // This comes first: it puts a trailing comma before a trailing comment.
    let separator = separator_if_needed(node, members, member_index, c);
    c.hard_line();
    node::print(member, c);
    if !separator.is_null() {
      c.emit(separator);
    }

    last_member_forced_blank_line = blank_line_is_forced;
  }

  if let Some(code) = unformatted_code
    && !code.is_empty()
  {
    c.text(dotnet_trim(&code));
  }
}

fn is_comment(kind: SyntaxKind) -> bool {
  matches!(
    kind,
    SyntaxKind::SingleLineCommentTrivia
      | SyntaxKind::MultiLineCommentTrivia
      | SyntaxKind::SingleLineDocumentationCommentTrivia
      | SyntaxKind::MultiLineDocumentationCommentTrivia
  )
}

/// `GetSeparatorIfNeeded`, to place after the member.
fn separator_if_needed<'a>(
  node: Node<'a>,
  members: Members<'a>,
  member_index: usize,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let Members::Separated(list) = members else { return Doc::Null };
  if member_index < list.separator_count() {
    return token::doc(list.separator(member_index), c);
  }
  if node.kind() == SyntaxKind::EnumDeclaration {
    let close_brace_token = EnumDeclarationSyntax(node).close_brace_token();
    match first_comment(list.get(member_index).trailing_trivia()) {
      Some(comment) => {
        let comma = trailing_comma::print(close_brace_token, true, c);
        c.state.trailing_comma = Some((comment, comma));
      }
      None => {
        let comma = trailing_comma::print(close_brace_token, false, c);
        if let trailing_comma::Comma::Null = comma {
          return Doc::Null;
        }
        return c.piece(|c| trailing_comma::emit(comma, c));
      }
    }
  }
  Doc::Null
}
