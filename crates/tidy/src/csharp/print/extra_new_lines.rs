//! `ExtraNewLines`: the blank line before a node, if it had one.

use super::prelude::*;

pub(crate) fn print<'a>(node: Node<'a>) -> Doc<'a> {
  if node.parent().is_some_and(|it| it.kind() == SyntaxKind::GlobalStatement) {
    return Doc::Null;
  }
  print_trivia(node.leading_trivia())
}

pub(crate) fn print_trivia<'a>(trivia: TriviaList<'a>) -> Doc<'a> {
  for leading_trivia in trivia.iter() {
    match leading_trivia.kind() {
      // Only one line.
      SyntaxKind::EndOfLineTrivia => return Doc::HARD_LINE,
      SyntaxKind::WhitespaceTrivia => {}
      _ => return Doc::Null,
    }
  }
  Doc::Null
}
