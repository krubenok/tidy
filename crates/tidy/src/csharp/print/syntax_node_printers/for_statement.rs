//! `ForStatement`: `for (var i = 0; i < n; i++)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ForStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.for_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group(|c| {
        c.indent(|c| {
          c.soft_line();
          c.group(|c| {
            match node.declaration() {
              Some(declaration) => variable_declaration::print(declaration, c),
              None => c.null(),
            }
            separated_syntax_list::print(node.initializers(), node::print, Doc::Text(" "), c);
            token::print(node.first_semicolon_token(), c);
          });
          match node.condition() {
            Some(condition) => c.concat(|c| {
              c.line();
              node::print(condition, c);
            }),
            None => c.line(),
          }
          token::print(node.second_semicolon_token(), c);
          c.line();
          c.group(|c| {
            c.indent(|c| {
              separated_syntax_list::print(node.incrementors(), node::print, Doc::LINE, c)
            })
          });
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
    });
    let statement = node.statement();
    if statement.kind() == SyntaxKind::ForStatement {
      c.group(|c| {
        c.hard_line();
        print(ForStatementSyntax(statement.0), c);
      });
    } else {
      optional_braces::print(statement, c);
    }
  })
}
