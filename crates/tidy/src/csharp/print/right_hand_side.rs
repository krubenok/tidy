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

pub(crate) fn print<'a>(
  left_node: Node<'a>,
  left_doc: Doc<'a>,
  operator_doc: Doc<'a>,
  right_node: Node<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let layout = determine_layout(left_node, right_node);
  let group_id = if layout == Layout::Fluid { c.next_group_id("Fluid") } else { GroupId::NONE };
  match layout {
    Layout::BasicConcatWithoutLine => {
      let right = node::print(right_node, c);
      d.concat([left_doc, operator_doc, right])
    }
    Layout::BasicConcatWithSpace => {
      let right = node::print(right_node, c);
      d.concat([left_doc, operator_doc, Doc::Text(" "), right])
    }
    Layout::BreakAfterOperator => {
      let right = node::print(right_node, c);
      d.group_of([d.group(left_doc), operator_doc, d.group(d.indent_of([Doc::LINE, right]))])
    }
    Layout::BreakBeforeCoalesce => {
      print_break_before_coalesce(left_doc, operator_doc, BinaryExpressionSyntax(right_node), c)
    }
    Layout::Chain => {
      let right = node::print(right_node, c);
      d.concat([d.group(left_doc), operator_doc, Doc::LINE, right])
    }
    Layout::ChainTail => {
      let right = node::print(right_node, c);
      d.concat([d.group(left_doc), operator_doc, d.indent_of([Doc::LINE, right])])
    }
    Layout::Fluid => {
      let right = node::print(right_node, c);
      d.group_of([
        d.group(left_doc),
        operator_doc,
        d.group_with_id(Some(group_id), d.indent(Doc::LINE)),
        d.indent_if_break(right, group_id),
      ])
    }
  }
}

fn print_break_before_coalesce<'a>(
  left_doc: Doc<'a>,
  operator_doc: Doc<'a>,
  right_node: BinaryExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let group_id = c.next_group_id("BreakBeforeCoalesce");
  let docs = binary_expression::print_parts(right_node.0, c);
  let rest = &docs[1..];
  d.group_of([
    d.group(left_doc),
    operator_doc,
    d.group_with_id(Some(group_id), d.indent(Doc::LINE)),
    d.indent_if_break(
      d.group_of([
        docs[0],
        d.if_break(
          d.concat_iter(rest.iter().copied()),
          d.indent(d.concat_iter(rest.iter().copied())),
          Some(group_id),
        ),
      ]),
      group_id,
    ),
  ])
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
