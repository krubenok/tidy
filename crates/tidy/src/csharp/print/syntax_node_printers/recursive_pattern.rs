//! `RecursivePattern`: `A(1, 2) { B: 3 } x`.

use super::super::prelude::*;

pub(crate) fn print_with_out_type<'a>(node: RecursivePatternSyntax<'a>, c: &mut Context<'a>) {
  print_impl(node, false, c)
}

pub(crate) fn print<'a>(node: RecursivePatternSyntax<'a>, c: &mut Context<'a>) {
  print_impl(node, true, c)
}

fn print_impl<'a>(node: RecursivePatternSyntax<'a>, include_type: bool, c: &mut Context<'a>) {
  c.concat(|c| {
    if let Some(type_) = node.type_()
      && include_type
    {
      node::print(type_, c);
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
      c.emit(if no_line { Doc::Null } else { Doc::SOFT_LINE });
      c.group(|c| {
        token::print(clause.open_paren_token(), c);
        c.indent(|c| {
          c.soft_line();
          separated_syntax_list::print(
            clause.subpatterns(),
            print_positional_subpattern,
            Doc::LINE,
            c,
          );
        });
        c.soft_line();
        token::print(clause.close_paren_token(), c);
      });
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
      let first = if clause.subpatterns().is_empty() { Doc::Null } else { Doc::LINE };
      c.group(|c| {
        c.emit(line);
        token::print(clause.open_brace_token(), c);
        c.indent(|c| {
          c.emit(first);
          separated_syntax_list::print(
            clause.subpatterns(),
            print_property_subpattern,
            Doc::LINE,
            c,
          );
        });
        c.line();
        token::print(clause.close_brace_token(), c);
      });
    }
    if let Some(designation) = node.designation() {
      c.text(" ");
      node::print(designation, c);
    }
  })
}

fn print_positional_subpattern<'a>(node: SubpatternSyntax<'a>, c: &mut Context<'a>) {
  c.concat(|c| {
    match node.0.node_at(0) {
      Some(name_colon) if name_colon.kind() == SyntaxKind::NameColon => {
        base_expression_colon::print(BaseExpressionColonSyntax(name_colon), c)
      }
      _ => c.null(),
    }
    node::print(node.pattern(), c);
  })
}

fn print_property_subpattern<'a>(node: SubpatternSyntax<'a>, c: &mut Context<'a>) {
  c.group(|c| {
    node::print_opt(node.expression_colon().map(|it| it.0), c);
    node::print(node.pattern(), c);
  })
}
