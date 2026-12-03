//! `CommonForEachStatement`: `foreach (var x in y)`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CommonForEachStatementSyntax<'a>, c: &mut Context<'a>) {
  let variable = c.piece(|c| match node.kind() {
    SyntaxKind::ForEachStatement => {
      let for_each = ForEachStatementSyntax(node.0);
      c.concat(|c| {
        node::print(for_each.type_(), c);
        c.text(" ");
        token::print(for_each.identifier(), c);
      })
    }
    SyntaxKind::ForEachVariableStatement => {
      node::print(ForEachVariableStatementSyntax(node.0).variable(), c)
    }
    _ => c.null(),
  });
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.await_keyword(), c);
      if node.await_keyword().is_none() {
        c.null()
      } else {
        c.text(" ")
      }
      token::print(node.for_each_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group(|c| {
        c.indent(|c| {
          c.soft_line();
          c.emit(variable);
          c.text(" ");
          token::print(node.in_keyword(), c);
          c.text(" ");
          node::print(node.expression(), c);
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
    });
    let statement = node.statement();
    if nodes::is_common_for_each_statement(statement.kind()) {
      c.group(|c| {
        c.hard_line();
        print(CommonForEachStatementSyntax(statement.0), c);
      });
    } else {
      optional_braces::print(statement, c);
    }
  })
}
