//! `SwitchExpression`: `x switch { 1 => a, _ => b }`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: SwitchExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let arms = separated_syntax_list::print_with_trailing_comma(
    node.arms(),
    print_arm,
    Doc::HARD_LINE,
    c,
    Some(node.close_brace_token()),
  );
  let sections = d.group_of([d.indent_of([Doc::HARD_LINE, arms]), Doc::HARD_LINE]);
  remove_initial_double_hard_line(sections);
  d.concat([
    node::print(node.governing_expression(), c),
    Doc::Text(" "),
    token::print(node.switch_keyword(), c),
    Doc::HARD_LINE,
    token::print(node.open_brace_token(), c),
    sections,
    token::print(node.close_brace_token(), c),
  ])
}

fn print_arm<'a>(arm: SwitchExpressionArmSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let arrow_has_comment = arm.equals_greater_than_token().leading_trivia().any_comment();
  let group_id_2 = if arrow_has_comment { GroupId::NONE } else { c.next_group_id("") };
  let inner_contents = if arrow_has_comment {
    let arrow = token::print_with_suffix(arm.equals_greater_than_token(), Doc::Text(" "), c);
    let expression = node::print(arm.expression(), c);
    d.indent(d.concat([Doc::LINE, arrow, expression]))
  } else {
    let arrow = token::print(arm.equals_greater_than_token(), c);
    let expression = node::print(arm.expression(), c);
    d.concat([
      Doc::Text(" "),
      arrow,
      d.group_with_id(Some(group_id_2), d.indent(Doc::LINE)),
      d.indent_if_break(expression, group_id_2),
    ])
  };
  let group_id_1 = c.next_group_id("");
  let pattern = node::print(arm.pattern(), c);
  let when_clause = node::print_opt(arm.when_clause().map(|it| it.0), c);
  d.concat([
    extra_new_lines::print(arm.0),
    d.group_of([
      d.group_with_id(Some(group_id_1), d.concat([pattern, when_clause])),
      inner_contents,
    ]),
  ])
}
