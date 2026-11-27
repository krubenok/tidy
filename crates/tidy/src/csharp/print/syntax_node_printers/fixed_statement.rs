//! `FixedStatement`: `fixed (int* p = a) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: FixedStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let extra = extra_new_lines::print(node.0);
  let head = d.group_of([
    token::print(node.fixed_keyword(), c),
    Doc::Text(" "),
    token::print(node.open_paren_token(), c),
    {
      let declaration = node::print(node.declaration().0, c);
      d.group_of([d.indent_of([Doc::SOFT_LINE, declaration]), Doc::SOFT_LINE])
    },
    token::print(node.close_paren_token(), c),
    d.if_break(Doc::Null, Doc::SOFT_LINE, None),
  ]);
  let statement = node.statement();
  let body = if statement.kind() == SyntaxKind::Block {
    block::print(BlockSyntax(statement.0), c)
  } else {
    let printed = node::print(statement.0, c);
    d.indent_if(statement.kind() != SyntaxKind::FixedStatement, d.concat([Doc::HARD_LINE, printed]))
  };
  d.concat([extra, head, body])
}
