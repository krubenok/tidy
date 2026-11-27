//! `SwitchStatement`: `switch (x) { case 1: break; }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchStatementSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let sections_list = node.sections();
  let sections = if sections_list.is_empty() {
    Doc::Text(" ")
  } else {
    let mut printed = d.vec(sections_list.len() * 2);
    for (index, section) in sections_list.iter().enumerate() {
      if index != 0 {
        printed.push(Doc::HARD_LINE);
      }
      printed.push(switch_section::print(section, c));
    }
    let joined = d.concat_vec(printed);
    d.concat([d.indent(d.concat([Doc::HARD_LINE, joined])), Doc::HARD_LINE])
  };
  remove_initial_double_hard_line(sections);
  let group_id = c.next_group_id("");
  d.concat([
    extra_new_lines::print(node.0),
    d.group_of([
      token::print(node.switch_keyword(), c),
      Doc::Text(" "),
      token::print(node.open_paren_token(), c),
      {
        let expression = node::print(node.expression(), c);
        d.group_with_id_of(group_id, [d.indent_of([Doc::SOFT_LINE, expression]), Doc::SOFT_LINE])
      },
      token::print(node.close_paren_token(), c),
      if sections_list.is_empty() { Doc::Text(" ") } else { Doc::LINE },
      token::print(node.open_brace_token(), c),
      sections,
      token::print(node.close_brace_token(), c),
    ]),
  ])
}
