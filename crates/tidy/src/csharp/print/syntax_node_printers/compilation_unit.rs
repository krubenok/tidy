//! `CompilationUnit`: a whole file.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CompilationUnitSyntax<'a>, c: &mut Context<'a>) {
  let end_of_file_trivia = node.end_of_file_token().leading_trivia();
  // A comment at the end looks at the last doc before it, so the stream keeps track.
  c.out.force(!end_of_file_trivia.is_empty());
  c.concat(|c| {
    namespace_like_printer::print_compilation_unit(node, c);
    // This adds many `HardLineForTrivia`, but some cases need it.
    let final_trivia = token::print_leading_trivia_with_new_lines(end_of_file_trivia, c);
    if !final_trivia.is_empty() {
      // Keeps a comment at the end of a file from adding blank lines each time.
      let previous_ends_with_two_lines = c.out.last_ends_with_two_hard_lines();
      if final_trivia.len() > 1 && previous_ends_with_two_lines {
        let start = final_trivia
          .iter()
          .position(|it| {
            !matches!(it, Doc::Line(Line::HardForTrivia | Line::HardIfNoPreviousLineForTrivia))
          })
          .unwrap_or(final_trivia.len());
        c.kept_concat(|c| c.emit_all(&final_trivia[start..]));
      } else {
        // A literal line of a directive trims the line before it.
        c.emit(Doc::HARD_LINE_IF_NO_PREVIOUS_LINE);
        token::emit_list(&final_trivia, c);
      }
    }
    c.emit(Doc::HARD_LINE_IF_NO_PREVIOUS_LINE);
  });
  c.out.force(false);
}
