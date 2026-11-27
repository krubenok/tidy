//! `RecursivePattern`: `A(1, 2) { B: 3 } x`.

use super::super::prelude::*;

pub(crate) fn print_with_out_type<'a>(
  node: RecursivePatternSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  print_impl(node, false, c)
}

pub(crate) fn print<'a>(node: RecursivePatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  print_impl(node, true, c)
}

fn print_impl<'a>(
  node: RecursivePatternSyntax<'a>,
  include_type: bool,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let mut result = d.vec(6);
  if let Some(type_) = node.type_()
    && include_type
  {
    result.push(node::print(type_, c));
  }
  if let Some(clause) = node.positional_pattern_clause() {
    let no_line = node.parent().is_some_and(|parent| match parent.kind() {
      SyntaxKind::SwitchExpressionArm
      | SyntaxKind::IsPatternExpression
      | SyntaxKind::CasePatternSwitchLabel => true,
      kind if nodes::is_binary_pattern(kind) => parent.parent().is_some_and(|it| {
        matches!(it.kind(), SyntaxKind::SwitchExpressionArm | SyntaxKind::CasePatternSwitchLabel)
      }),
      _ => false,
    });
    result.push(if no_line { Doc::Null } else { Doc::SOFT_LINE });
    let open = token::print(clause.open_paren_token(), c);
    let subpatterns =
      separated_syntax_list::print(clause.subpatterns(), print_positional_subpattern, Doc::LINE, c);
    result.push(d.group_of([
      open,
      d.indent_of([Doc::SOFT_LINE, subpatterns]),
      Doc::SOFT_LINE,
      token::print(clause.close_paren_token(), c),
    ]));
  }
  if let Some(clause) = node.property_pattern_clause() {
    let line = if node.type_().is_some()
      && !super::super::syntax_node_extensions::any_comment_or_directive(
        clause.open_brace_token().leading_trivia(),
      ) {
      Doc::LINE
    } else {
      Doc::Null
    };
    let open = token::print(clause.open_brace_token(), c);
    let first = if clause.subpatterns().is_empty() { Doc::Null } else { Doc::LINE };
    let subpatterns =
      separated_syntax_list::print(clause.subpatterns(), print_property_subpattern, Doc::LINE, c);
    result.push(d.group_of([
      line,
      open,
      d.indent_of([first, subpatterns]),
      Doc::LINE,
      token::print(clause.close_brace_token(), c),
    ]));
  }
  if let Some(designation) = node.designation() {
    result.push(Doc::Text(" "));
    result.push(node::print(designation, c));
  }
  d.concat_vec(result)
}

fn print_positional_subpattern<'a>(node: SubpatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.concat([
    match node.0.node_at(0) {
      Some(name_colon) if name_colon.kind() == SyntaxKind::NameColon => {
        base_expression_colon::print(BaseExpressionColonSyntax(name_colon), c)
      }
      _ => Doc::Null,
    },
    node::print(node.pattern(), c),
  ])
}

fn print_property_subpattern<'a>(node: SubpatternSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  d.group_of([
    node::print_opt(node.expression_colon().map(|it| it.0), c),
    node::print(node.pattern(), c),
  ])
}
