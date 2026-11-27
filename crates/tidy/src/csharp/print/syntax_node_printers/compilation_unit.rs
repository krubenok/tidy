//! `CompilationUnit`: a whole file.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CompilationUnitSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(16);
  namespace_like_printer::print_compilation_unit(node, &mut docs, c);
  // This adds many `HardLineForTrivia`, but some cases need it.
  let final_trivia =
    token::print_leading_trivia_with_new_lines(node.end_of_file_token().leading_trivia(), c);
  if !final_trivia.is_null() {
    // Keeps a comment at the end of a file from adding blank lines each time.
    let previous_ends_with_two_lines =
      docs.last().and_then(|it| it.concat_items()).is_some_and(|it| {
        let items = it.items();
        items.len() > 1
          && items[items.len() - 1].get().is_hard_line()
          && items[items.len() - 2].get().is_hard_line()
      });
    if let Some(list) = final_trivia.concat_items()
      && list.len() > 1
      && previous_ends_with_two_lines
    {
      while !list.is_empty()
        && matches!(list.get(0), Doc::Line(line) if line == crate::csharp::doc::Line::HardForTrivia || line == crate::csharp::doc::Line::HardIfNoPreviousLineForTrivia)
      {
        list.remove(0);
      }
      docs.push(final_trivia);
    } else {
      // A literal line of a directive trims the line before it.
      docs.push(Doc::HARD_LINE_IF_NO_PREVIOUS_LINE);
      docs.push(final_trivia);
    }
  }
  docs.push(Doc::HARD_LINE_IF_NO_PREVIOUS_LINE);
  d.concat_vec(docs)
}
