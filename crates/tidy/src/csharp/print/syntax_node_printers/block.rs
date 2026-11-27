//! `Block`: statements in braces.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BlockSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let statements = node.statements();
  let parent_kind = node.parent().map(|it| it.kind());
  if statements.is_empty()
    && parent_kind == Some(SyntaxKind::MethodDeclaration)
    && !token::has_comments(node.close_brace_token())
  {
    return d.concat([
      Doc::Text(" "),
      token::print(node.open_brace_token(), c),
      Doc::Text(" "),
      token::print(node.close_brace_token(), c),
    ]);
  }
  let statement_separator =
    if parent_kind.is_some_and(nodes::is_accessor_declaration) && statements.len() <= 1 {
      Doc::LINE
    } else {
      Doc::HARD_LINE
    };
  let mut inner_doc = Doc::Null;
  if !statements.is_empty() {
    let printed = csharpier_ignore::print_nodes_respecting_range_ignore(statements, c);
    let mut joined = d.vec(printed.len() * 2);
    for (index, statement) in printed.into_iter().enumerate() {
      if index != 0 {
        joined.push(statement_separator);
      }
      joined.push(statement);
    }
    inner_doc = d.indent_of([statement_separator, d.concat_vec(joined)]);
    remove_initial_double_hard_line(inner_doc);
  }
  let result = d.group_of([
    if matches!(
      parent_kind,
      Some(
        SyntaxKind::ParenthesizedLambdaExpression | SyntaxKind::Block | SyntaxKind::GlobalStatement
      )
    ) {
      Doc::Null
    } else {
      Doc::LINE
    },
    token::print(node.open_brace_token(), c),
    if statements.is_empty() { Doc::Text(" ") } else { d.concat([inner_doc, statement_separator]) },
    token::print(node.close_brace_token(), c),
  ]);
  if parent_kind == Some(SyntaxKind::Block) {
    d.concat([extra_new_lines::print(node.0), result])
  } else {
    result
  }
}
