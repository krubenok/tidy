//! `SwitchExpression`: `x switch { 1 => a, _ => b }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchExpressionSyntax<'a>, c: &mut Context<'a>) {
  // CSharpier prints the arms first.
  let sections = c.piece(|c| {
    c.remove_initial_double_hard_line(|c| {
      c.group(|c| {
        c.indent(|c| {
          c.hard_line();
          separated_syntax_list::print_with_trailing_comma(
            node.arms(),
            print_arm,
            Doc::HARD_LINE,
            c,
            Some(node.close_brace_token()),
          );
        });
        c.hard_line();
      })
    })
  });
  c.concat(|c| {
    node::print(node.governing_expression(), c);
    c.text(" ");
    token::print(node.switch_keyword(), c);
    c.hard_line();
    token::print(node.open_brace_token(), c);
    c.emit(sections);
    token::print(node.close_brace_token(), c);
  })
}

fn print_arm<'a>(arm: SwitchExpressionArmSyntax<'a>, c: &mut Context<'a>) {
  let arrow_has_comment = arm.equals_greater_than_token().leading_trivia().any_comment();
  let group_id_2 = if arrow_has_comment { GroupId::NONE } else { c.next_group_id("") };
  // CSharpier prints the arrow and the expression before the pattern.
  let inner_contents = c.piece(|c| {
    if arrow_has_comment {
      c.indent(|c| {
        c.concat(|c| {
          c.line();
          token::print_with_suffix(arm.equals_greater_than_token(), Doc::Text(" "), c);
          node::print(arm.expression(), c);
        })
      })
    } else {
      c.concat(|c| {
        c.text(" ");
        token::print(arm.equals_greater_than_token(), c);
        c.group_with_id(group_id_2, |c| c.indent(Context::line));
        c.indent_if_break(group_id_2, |c| node::print(arm.expression(), c));
      })
    }
  });
  let group_id_1 = c.next_group_id("");
  c.concat(|c| {
    c.emit(extra_new_lines::print(arm.0));
    c.group(|c| {
      c.group_with_id(group_id_1, |c| {
        c.concat(|c| {
          node::print(arm.pattern(), c);
          node::print_opt(arm.when_clause().map(|it| it.0), c);
        })
      });
      c.emit(inner_contents);
    })
  })
}
