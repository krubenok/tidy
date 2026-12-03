//! `Block`: statements in braces.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BlockSyntax<'a>, c: &mut Context<'a>) {
  let statements = node.statements();
  let parent_kind = node.parent().map(|it| it.kind());
  if statements.is_empty()
    && parent_kind == Some(SyntaxKind::MethodDeclaration)
    && !token::has_comments(node.close_brace_token())
  {
    return c.concat(|c| {
      c.text(" ");
      token::print(node.open_brace_token(), c);
      c.text(" ");
      token::print(node.close_brace_token(), c);
    });
  }
  let statement_separator =
    if parent_kind.is_some_and(nodes::is_accessor_declaration) && statements.len() <= 1 {
      Doc::LINE
    } else {
      Doc::HARD_LINE
    };
  let print_block = |c: &mut Context<'a>| {
    c.group(|c| {
      c.emit(
        if matches!(
          parent_kind,
          Some(
            SyntaxKind::ParenthesizedLambdaExpression
              | SyntaxKind::Block
              | SyntaxKind::GlobalStatement
          )
        ) {
          Doc::Null
        } else {
          Doc::LINE
        },
      );
      // CSharpier prints the statements before the braces; tokens print the same in either order.
      c.check_order();
      token::print(node.open_brace_token(), c);
      if statements.is_empty() {
        c.text(" ");
      } else {
        c.concat(|c| {
          c.remove_initial_double_hard_line(|c| {
            c.indent(|c| {
              c.emit(statement_separator);
              csharpier_ignore::print_nodes_respecting_range_ignore(
                statements,
                statement_separator,
                c,
              );
            })
          });
          c.emit(statement_separator);
        });
      }
      token::print(node.close_brace_token(), c);
    })
  };
  if parent_kind == Some(SyntaxKind::Block) {
    c.concat(|c| {
      c.emit(extra_new_lines::print(node.0));
      print_block(c);
    })
  } else {
    print_block(c)
  }
}
