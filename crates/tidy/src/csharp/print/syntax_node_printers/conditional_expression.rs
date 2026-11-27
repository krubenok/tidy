//! `ConditionalExpression`: `a ? b : c`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ConditionalExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  if node.when_true().kind() != SyntaxKind::ConditionalExpression
    && node.when_false().kind() == SyntaxKind::ConditionalExpression
  {
    print_with_chained_formatting(node, c)
  } else {
    print_with_regular_formatting(node, c)
  }
}

pub(crate) fn print_with_regular_formatting<'a>(
  node: ConditionalExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let when_true = match node.when_true() {
    it if it.kind() == SyntaxKind::ConditionalExpression => {
      print_with_regular_formatting(ConditionalExpressionSyntax(it), c)
    }
    it => node::print(it, c),
  };
  let when_false = match node.when_false() {
    it if it.kind() == SyntaxKind::ConditionalExpression => {
      print_with_regular_formatting(ConditionalExpressionSyntax(it), c)
    }
    it => node::print(it, c),
  };
  let inner_contents = [
    Doc::LINE,
    token::print_with_suffix(node.question_token(), Doc::Text(" "), c),
    when_true,
    Doc::LINE,
    token::print_with_suffix(node.colon_token(), Doc::Text(" "), c),
    when_false,
  ];
  let parent_is_conditional =
    node.parent().is_some_and(|it| it.kind() == SyntaxKind::ConditionalExpression);
  let condition = node.condition();
  let outer_contents = [
    if parent_is_conditional { Doc::BreakParent } else { Doc::Null },
    if node.parent().is_some_and(|it| it.kind() == SyntaxKind::ReturnStatement)
      && (nodes::is_binary_expression(condition.kind())
        || condition.kind() == SyntaxKind::IsPatternExpression)
    {
      let condition = node::print(condition, c);
      d.indent(d.group_of([d.if_break(Doc::SOFT_LINE, Doc::Null, None), condition]))
    } else {
      node::print(condition, c)
    },
    d.indent_of(inner_contents),
  ];
  if parent_is_conditional { d.concat(outer_contents) } else { d.group_of(outer_contents) }
}

/// A chain of conditionals, in the `WhenFalse` of each: like a switch expression.
fn print_with_chained_formatting<'a>(
  node: ConditionalExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  let when_true_is_conditional = node.when_true().kind() == SyntaxKind::ConditionalExpression;
  let when_true = if when_true_is_conditional {
    print_with_chained_formatting(ConditionalExpressionSyntax(node.when_true()), c)
  } else {
    node::print(node.when_true(), c)
  };
  let when_false = match node.when_false() {
    it if it.kind() == SyntaxKind::ConditionalExpression => {
      print_with_chained_formatting(ConditionalExpressionSyntax(it), c)
    }
    it => node::print(it, c),
  };
  let parent = node.parent();
  let contents = d.group_of([
    if parent.is_some_and(|it| it.kind() == SyntaxKind::ConditionalExpression) {
      Doc::BreakParent
    } else {
      Doc::Null
    },
    d.group_of([
      node::print(node.condition(), c),
      d.indent_of([
        Doc::LINE,
        token::print_with_suffix(node.question_token(), Doc::Text(" "), c),
        d.indent_if(when_true_is_conditional, when_true),
      ]),
    ]),
    Doc::LINE,
    d.group_of([token::print_with_suffix(node.colon_token(), Doc::Text(" "), c), when_false]),
  ]);
  let indent = parent.is_some_and(|parent| match parent.kind() {
    SyntaxKind::ReturnStatement => true,
    SyntaxKind::Argument => parent.parent().is_some_and(|it| {
      it.kind() == SyntaxKind::ArgumentList && ArgumentListSyntax(it).arguments().len() > 1
    }),
    _ => false,
  });
  if indent { d.indent(contents) } else { contents }
}
