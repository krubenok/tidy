//! `SyntaxNodeExtensions`, `SyntaxTriviaExtensions` and the like: what CSharpier adds to Roslyn's types.

use super::prelude::*;

/// `HasParent`: whether an ancestor of `node` is of the type that `is` tells.
pub(crate) fn has_parent(node: Node<'_>, is: fn(SyntaxKind) -> bool) -> bool {
  node.ancestors().any(|it| is(it.kind()))
}

/// `AnyCommentOrDirective`.
pub(crate) fn any_comment_or_directive(trivia: TriviaList<'_>) -> bool {
  trivia.iter().any(|it| it.is_comment() || it.is_directive())
}

/// `IndexOfNextEndOfLine`: the index of the line break after `start`, past whitespace, or `None`.
pub(crate) fn index_of_next_end_of_line(trivia: TriviaList<'_>, start: usize) -> Option<usize> {
  for index in start + 1..trivia.len() {
    match trivia.get(index).kind() {
      SyntaxKind::WhitespaceTrivia => continue,
      SyntaxKind::EndOfLineTrivia => return Some(index),
      _ => return None,
    }
  }
  None
}

/// The first comment in `trivia`: `FirstOrDefault(o => o.IsComment())`.
pub(crate) fn first_comment(trivia: TriviaList<'_>) -> Option<Trivia<'_>> {
  trivia.iter().find(|it| it.is_comment())
}

/// Whether any trivia of the tokens of `node` that overlaps `start..end` is a comment or a directive:
/// `DescendantTrivia(TextSpan.FromBounds(start, end)).Any(o => o.IsComment() || o.IsDirective)`.
pub(crate) fn any_comment_or_directive_between(node: Node<'_>, start: usize, end: usize) -> bool {
  for token in node.tokens() {
    if token.full_span_start() >= end {
      break;
    }
    if token.full_span_end() <= start {
      continue;
    }
    let found = token.leading_trivia().iter().chain(token.trailing_trivia().iter()).any(|it| {
      it.span_start() < end && it.span_end() > start && (it.is_comment() || it.is_directive())
    });
    if found {
      return true;
    }
  }
  false
}

/// The length of `text` in UTF-16 units, .NET's `string.Length`.
pub(crate) fn utf16_len(text: &str) -> usize {
  if text.is_ascii() { text.len() } else { text.chars().map(char::len_utf16).sum() }
}

/// Whether a node of `kind` is a `TypeDeclarationSyntax`: a class, struct, interface, record, union or extension.
pub(crate) fn is_type_declaration(kind: SyntaxKind) -> bool {
  nodes::is_base_type_declaration(kind) && kind != SyntaxKind::EnumDeclaration
}

/// Roslyn's `Body` of a lambda or anonymous method: its block, or its expression.
pub(crate) fn lambda_body(node: Node<'_>) -> Option<Node<'_>> {
  let lambda = AnonymousFunctionExpressionSyntax(node);
  lambda.block().map(|it| it.0).or_else(|| lambda.expression_body())
}

/// Roslyn's `UsingDirectiveSyntax.Name`: its namespace or type, if it is a name.
pub(crate) fn using_name(node: UsingDirectiveSyntax<'_>) -> Option<Node<'_>> {
  let name = node.namespace_or_type();
  nodes::is_name(name.kind()).then_some(name)
}
