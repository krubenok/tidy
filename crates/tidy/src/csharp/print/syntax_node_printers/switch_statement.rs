//! `SwitchStatement`: `switch (x) { case 1: break; }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchStatementSyntax<'a>, c: &mut Context<'a>) {
  let sections_list = node.sections();
  // CSharpier prints the sections first.
  let sections = c.piece(|c| {
    c.remove_initial_double_hard_line(|c| {
      if sections_list.is_empty() {
        c.text(" ");
      } else {
        c.concat(|c| {
          c.indent(|c| {
            c.concat(|c| {
              c.hard_line();
              c.concat(|c| {
                for (index, section) in sections_list.iter().enumerate() {
                  if index != 0 {
                    c.hard_line();
                  }
                  switch_section::print(section, c);
                }
              });
            })
          });
          c.hard_line();
        });
      }
    })
  });
  let group_id = c.next_group_id("");
  c.concat(|c| {
    c.emit(extra_new_lines::print(node.0));
    c.group(|c| {
      token::print(node.switch_keyword(), c);
      c.text(" ");
      token::print(node.open_paren_token(), c);
      c.group_with_id(group_id, |c| {
        c.indent(|c| {
          c.soft_line();
          node::print(node.expression(), c);
        });
        c.soft_line();
      });
      token::print(node.close_paren_token(), c);
      c.emit(if sections_list.is_empty() { Doc::Text(" ") } else { Doc::LINE });
      token::print(node.open_brace_token(), c);
      c.emit(sections);
      token::print(node.close_brace_token(), c);
    })
  })
}
