//! `RightHandSide`: what follows `=` in assignments and declarations, and where it breaks.

use super::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
  BasicConcatWithoutLine,
  BasicConcatWithSpace,
  BreakAfterOperator,
  BreakBeforeCoalesce,
  Chain,
  ChainTail,
  Fluid,
}

/// Writes `left`, `operator` and the right side; `left` and `operator` write one doc each.
pub(crate) fn print<'a>(
  left_node: Node<'a>,
  left: impl FnOnce(&mut Context<'a>),
  operator: impl FnOnce(&mut Context<'a>),
  right_node: Node<'a>,
  c: &mut Context<'a>,
) {
  let layout = determine_layout(left_node, right_node);
  match layout {
    Layout::BasicConcatWithoutLine => c.concat(|c| {
      left(c);
      operator(c);
      node::print(right_node, c);
    }),
    Layout::BasicConcatWithSpace => c.concat(|c| {
      left(c);
      operator(c);
      c.text(" ");
      node::print(right_node, c);
    }),
    Layout::BreakAfterOperator => c.group(|c| {
      c.group(left);
      operator(c);
      c.group(|c| {
        c.indent(|c| {
          c.line();
          node::print(right_node, c);
        })
      });
    }),
    Layout::BreakBeforeCoalesce => {
      print_break_before_coalesce(left, operator, BinaryExpressionSyntax(right_node), c)
    }
    Layout::Chain => c.concat(|c| {
      c.group(left);
      operator(c);
      c.line();
      node::print(right_node, c);
    }),
    Layout::ChainTail => c.concat(|c| {
      c.group(left);
      operator(c);
      c.indent(|c| {
        c.line();
        node::print(right_node, c);
      });
    }),
    Layout::Fluid => c.group(|c| {
      c.group(left);
      operator(c);
      let group_id = c.next_group_id("Fluid");
      c.group_with_id(group_id, |c| c.indent(Context::line));
      c.indent_if_break(group_id, |c| node::print(right_node, c));
    }),
  }
}

fn print_break_before_coalesce<'a>(
  left: impl FnOnce(&mut Context<'a>),
  operator: impl FnOnce(&mut Context<'a>),
  right_node: BinaryExpressionSyntax<'a>,
  c: &mut Context<'a>,
) {
  c.group(|c| {
    c.group(left);
    operator(c);
    let group_id = c.next_group_id("BreakBeforeCoalesce");
    c.group_with_id(group_id, |c| c.indent(Context::line));
    c.indent_if_break(group_id, |c| {
      c.group(|c| {
        // The parts after the first are in the `IfBreak` twice.
        let mut rest = binary_expression::Rest::piece();
        binary_expression::print_parts(right_node.0, c, &mut Some(&mut rest));
        let rest = rest.finish(c);
        c.if_break(group_id, |c| c.emit(rest), |c| c.indent(|c| c.emit(rest)));
      })
    });
  })
}
fn determine_layout(left_node: Node<'_>, right_node: Node<'_>) -> Layout {
  if right_node.leading_trivia().any_comment() {
    return Layout::BreakAfterOperator;
  }

  let is_tail = !nodes::is_assignment_expression(right_node.kind());
  let should_use_chain_formatting = nodes::is_assignment_expression(left_node.kind())
    && left_node.parent().is_some_and(|parent| {
      (nodes::is_assignment_expression(parent.kind())
        || parent.kind() == SyntaxKind::EqualsValueClause)
        && (!is_tail
          || !parent.parent().is_some_and(|it| {
            matches!(
              it.kind(),
              SyntaxKind::ExpressionStatement
                | SyntaxKind::VariableDeclarator
                | SyntaxKind::ArrowExpressionClause
            )
          }))
    });
  if should_use_chain_formatting {
    return if is_tail { Layout::ChainTail } else { Layout::Chain };
  }

  let kind = right_node.kind();
  if (!is_tail
    && nodes::is_assignment_expression(AssignmentExpressionSyntax(right_node).right().kind()))
    || (kind == SyntaxKind::ObjectCreationExpression && {
      let creation = ObjectCreationExpressionSyntax(right_node);
      creation.type_().kind() == SyntaxKind::GenericName
        && creation.argument_list().is_some_and(|it| it.arguments().is_empty())
        && creation.initializer().is_none()
    })
  {
    return Layout::BreakAfterOperator;
  }

  if kind == SyntaxKind::CollectionExpression
    || (nodes::is_literal_expression(kind)
      && LiteralExpressionSyntax(right_node).token().kind()
        == SyntaxKind::MultiLineRawStringLiteralToken)
    || (kind == SyntaxKind::InterpolatedStringExpression
      && InterpolatedStringExpressionSyntax(right_node).string_start_token().kind()
        == SyntaxKind::InterpolatedMultiLineRawStringStartToken)
  {
    return Layout::BasicConcatWithSpace;
  }
  if nodes::is_initializer_expression(kind) {
    return Layout::BasicConcatWithoutLine;
  }
  if nodes::is_binary_expression(kind)
    && binary_expression::is_coalesce_with_non_binary_left(right_node)
  {
    return Layout::BreakBeforeCoalesce;
  }
  let break_after_operator = match kind {
    _ if nodes::is_binary_expression(kind) => true,
    SyntaxKind::CastExpression => {
      CastExpressionSyntax(right_node).type_().kind() == SyntaxKind::GenericName
    }
    SyntaxKind::ConditionalExpression => {
      let conditional = ConditionalExpressionSyntax(right_node);
      matches!(
        conditional.condition().kind(),
        k if nodes::is_binary_expression(k) || k == SyntaxKind::ParenthesizedExpression
      ) || (conditional.when_false().kind() == SyntaxKind::ConditionalExpression
        && conditional.when_true().kind() != SyntaxKind::ConditionalExpression)
    }
    SyntaxKind::InterpolatedStringExpression
    | SyntaxKind::IsPatternExpression
    | SyntaxKind::QueryExpression => true,
    _ if nodes::is_literal_expression(kind) => true,
    SyntaxKind::StackAllocArrayCreationExpression => {
      StackAllocArrayCreationExpressionSyntax(right_node).initializer().is_none()
    }
    _ => false,
  };
  if break_after_operator { Layout::BreakAfterOperator } else { Layout::Fluid }
}
