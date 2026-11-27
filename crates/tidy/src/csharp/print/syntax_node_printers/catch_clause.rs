//! `CatchClause`: `catch (Exception e) when (x) { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: CatchClauseSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let catch_keyword = token::print(node.catch_keyword(), c);
  let declaration = match node.declaration() {
    Some(declaration) => d.concat([
      Doc::Text(" "),
      token::print(declaration.open_paren_token(), c),
      node::print(declaration.type_(), c),
      if declaration.identifier().is_none() { Doc::Null } else { Doc::Text(" ") },
      token::print(declaration.identifier(), c),
      token::print(declaration.close_paren_token(), c),
    ]),
    None => Doc::Null,
  };
  let filter = match node.filter() {
    Some(filter) => d.indent_of([
      Doc::LINE,
      token::print_with_suffix(filter.when_keyword(), Doc::Text(" "), c),
      token::print(filter.open_paren_token(), c),
      {
        let expression = node::print(filter.filter_expression(), c);
        d.group_of([d.indent(expression), Doc::SOFT_LINE])
      },
      token::print(filter.close_paren_token(), c),
    ]),
    None => Doc::Null,
  };
  d.concat([catch_keyword, d.group_of([declaration, filter]), block::print(node.block(), c)])
}
