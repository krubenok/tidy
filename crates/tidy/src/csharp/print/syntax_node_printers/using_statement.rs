//! `UsingStatement`: `using (var x = y) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: UsingStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let mut docs = d.vec(4);
  docs.push(extra_new_lines::print(node.0));
  let head = d.group_of([
    token::print(node.await_keyword(), c),
    if node.await_keyword().is_none() { Doc::Null } else { Doc::Text(" ") },
    token::print(node.using_keyword(), c),
    Doc::Text(" "),
    token::print(node.open_paren_token(), c),
    {
      let declaration = match node.declaration() {
        Some(declaration) => variable_declaration::print(declaration, c),
        None => Doc::Null,
      };
      let expression = node::print_opt(node.expression(), c);
      d.group_of([d.indent_of([Doc::SOFT_LINE, declaration, expression]), Doc::SOFT_LINE])
    },
    token::print(node.close_paren_token(), c),
    d.if_break(Doc::Null, Doc::SOFT_LINE, None),
  ]);
  docs.push(head);
  let statement = node.statement();
  if statement.kind() == SyntaxKind::UsingStatement {
    docs.push(Doc::HARD_LINE);
    docs.push(node::print(statement.0, c));
  } else if statement.kind() == SyntaxKind::Block {
    docs.push(block::print(BlockSyntax(statement.0), c));
  } else {
    let printed = node::print(statement.0, c);
    docs.push(d.indent_of([Doc::HARD_LINE, printed]));
  }
  d.concat_vec(docs)
}
