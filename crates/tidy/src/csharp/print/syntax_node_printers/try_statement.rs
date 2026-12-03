//! `TryStatement`: `try { } catch { } finally { }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: TryStatementSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    attribute_lists::print(node.0, node.attribute_lists(), c);
    token::print(node.try_keyword(), c);
    block::print(node.block(), c);
    let catches = node.catches();
    c.emit(if catches.is_empty() { Doc::Null } else { Doc::HARD_LINE });
    c.concat(|c| {
      for (index, catch) in catches.iter().enumerate() {
        if index != 0 {
          c.hard_line();
        }
        catch_clause::print(catch, c);
      }
    });
    if let Some(finally) = node.finally() {
      c.hard_line();
      finally_clause::print(finally, c);
    }
  })
}
