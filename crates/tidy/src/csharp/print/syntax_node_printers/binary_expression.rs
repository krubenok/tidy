//! `BinaryExpression`: `a + b`, with operators of the same precedence in one group, after Prettier's `binaryish`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: BinaryExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  let docs = print_parts(node.0, c);
  let parent = node.parent();
  if parent.is_some_and(|it| it.kind() == SyntaxKind::IfStatement) {
    // Without a group, the `IfBreak`s of the `if` know when this breaks.
    return d.concat_iter(docs);
  }
  let should_not_indent = parent.is_some_and(|parent| match parent.kind() {
    SyntaxKind::ArrowExpressionClause
    | SyntaxKind::CatchFilterClause
    | SyntaxKind::CheckedExpression
    | SyntaxKind::UncheckedExpression
    | SyntaxKind::DoStatement
    | SyntaxKind::EqualsValueClause
    | SyntaxKind::ParenthesizedExpression
    | SyntaxKind::ParenthesizedLambdaExpression
    | SyntaxKind::SimpleLambdaExpression
    | SyntaxKind::SwitchExpression
    | SyntaxKind::SwitchStatement
    | SyntaxKind::WhereClause
    | SyntaxKind::WhileStatement => true,
    kind if nodes::is_assignment_expression(kind) => true,
    SyntaxKind::ReturnStatement => !is_coalesce_with_non_binary_left(node.0),
    SyntaxKind::ConditionalExpression => {
      let conditional = ConditionalExpressionSyntax(parent);
      conditional.when_true() != node.0 && conditional.when_false() != node.0
    }
    _ => false,
  });
  if should_not_indent {
    d.group(d.concat_iter(docs))
  } else {
    d.group_of([docs[0], d.indent(d.concat_iter(docs[1..].iter().copied()))])
  }
}

pub(crate) fn is_coalesce_with_non_binary_left(node: Node<'_>) -> bool {
  node.kind() == SyntaxKind::CoalesceExpression
    && !nodes::is_binary_expression(BinaryExpressionSyntax(node).left().kind())
    && !node.leading_trivia().any_comment()
}

/// Groups operators of the same precedence, so all of them break or none: `a != b && c != d` breaks at `&&` first.
pub(crate) fn print_parts<'a>(node: Node<'a>, c: &mut Context<'a>) -> SmallVec<[Doc<'a>; 8]> {
  let d = c.d;
  if !nodes::is_binary_expression(node.kind()) {
    let printed = node::print(node, c);
    return smallvec::smallvec![d.group(printed)];
  }
  if c.state.printing_depth > 200 {
    c.state.too_deep = true;
    return smallvec::smallvec![Doc::Null];
  }
  c.state.printing_depth += 1;
  let docs = print_parts_inner(BinaryExpressionSyntax(node), c);
  c.state.printing_depth -= 1;
  docs
}

fn print_parts_inner<'a>(
  node: BinaryExpressionSyntax<'a>,
  c: &mut Context<'a>,
) -> SmallVec<[Doc<'a>; 8]> {
  let d = c.d;
  let mut docs: SmallVec<[Doc<'a>; 8]> = SmallVec::new();
  let kind = node.kind();
  let parent = node.parent();
  // This group keeps `== 0` and the like from ending up on a line of their own.
  let should_group = (kind != SyntaxKind::CoalesceExpression
    || should_group_null_coalescing_syntax(node))
    && parent.is_none_or(|it| it.kind() != kind)
    && Some(get_precedence(node.0)) != parent.map(get_precedence)
    && !nodes::is_binary_expression(node.left().kind())
    && !nodes::is_binary_expression(node.right().kind())
    && node.left().kind() != SyntaxKind::IsPatternExpression;

  // Nested `??` are on the right, the rest on the left.
  let binary_on_the_right = kind == SyntaxKind::CoalesceExpression;
  if binary_on_the_right {
    docs.push(node::print(node.left(), c));
    docs.push(Doc::LINE);
    docs.push(token::print(node.operator_token(), c));
    docs.push(Doc::Text(" "));
  }

  let possible_binary = if binary_on_the_right { node.right() } else { node.left() };
  // `1 + 2 - 3` parses as `(1 + 2) - 3`, so the rest of an expression of one precedence is on the left. A binary
  // expression on the right has another precedence, and is a group of its own.
  if nodes::is_binary_expression(possible_binary.kind())
    && should_flatten(
      node.operator_token(),
      BinaryExpressionSyntax(possible_binary).operator_token(),
    )
  {
    docs.extend(print_parts(possible_binary, c));
  } else {
    docs.push(node::print(possible_binary, c));
  }

  if binary_on_the_right {
    return if should_group {
      let rest = d.concat_iter(docs[1..].iter().copied());
      smallvec::smallvec![docs[0], d.group(rest)]
    } else {
      docs
    };
  }

  let right = d.concat([
    Doc::LINE,
    token::print(node.operator_token(), c),
    Doc::Text(" "),
    node::print(node.right(), c),
  ]);
  docs.push(if should_group { d.group(right) } else { right });
  docs
}

fn should_group_null_coalescing_syntax(node: BinaryExpressionSyntax<'_>) -> bool {
  if node.kind() != SyntaxKind::CoalesceExpression {
    return false;
  }
  let left = node.left();
  is_terminal_invocation(left)
    || left.kind() == SyntaxKind::ParenthesizedExpression
    || (left.kind() == SyntaxKind::CastExpression
      && CastExpressionSyntax(left).expression().kind() == SyntaxKind::ParenthesizedExpression)
    || left.kind() == SyntaxKind::SwitchExpression
}

fn is_terminal_invocation(expression: Node<'_>) -> bool {
  match expression.kind() {
    SyntaxKind::InvocationExpression => !has_invocation_excluding_leftmost_parenthesized(
      InvocationExpressionSyntax(expression).expression(),
    ),
    SyntaxKind::ConditionalAccessExpression => {
      let conditional_access = ConditionalAccessExpressionSyntax(expression);
      is_terminal_invocation_in_when_not_null(conditional_access.when_not_null())
        && !has_invocation_excluding_leftmost_parenthesized(conditional_access.expression())
    }
    SyntaxKind::AwaitExpression => {
      is_terminal_invocation(AwaitExpressionSyntax(expression).expression())
    }
    _ => false,
  }
}

fn is_terminal_invocation_in_when_not_null(when_not_null: Node<'_>) -> bool {
  let rightmost = get_rightmost_expression(when_not_null);
  if rightmost.kind() != SyntaxKind::InvocationExpression {
    return false;
  }
  !std::iter::once(when_not_null)
    .chain(when_not_null.descendants())
    .any(|it| it.kind() == SyntaxKind::InvocationExpression && it != rightmost)
}

fn get_rightmost_expression(expression: Node<'_>) -> Node<'_> {
  match expression.kind() {
    SyntaxKind::InvocationExpression => expression,
    SyntaxKind::ConditionalAccessExpression => {
      get_rightmost_expression(ConditionalAccessExpressionSyntax(expression).when_not_null())
    }
    kind if nodes::is_member_access_expression(kind) => {
      get_rightmost_expression(MemberAccessExpressionSyntax(expression).expression())
    }
    _ => expression,
  }
}

fn has_invocation_excluding_leftmost_parenthesized(expression: Node<'_>) -> bool {
  let leftmost = get_leftmost_expression(expression);
  let excluded = (leftmost.kind() == SyntaxKind::ParenthesizedExpression).then_some(leftmost);
  // `DescendantNodesAndSelf(o => o != excluded)`: doesn't go into the excluded node.
  let mut stack: SmallVec<[Node<'_>; 16]> = smallvec::smallvec![expression];
  while let Some(node) = stack.pop() {
    if Some(node) != excluded
      && matches!(
        node.kind(),
        SyntaxKind::InvocationExpression | SyntaxKind::ConditionalAccessExpression
      )
    {
      return true;
    }
    if Some(node) != excluded {
      stack.extend(node.child_nodes().rev());
    }
  }
  false
}

fn get_leftmost_expression(expression: Node<'_>) -> Node<'_> {
  match expression.kind() {
    kind if nodes::is_member_access_expression(kind) => {
      get_leftmost_expression(MemberAccessExpressionSyntax(expression).expression())
    }
    SyntaxKind::InvocationExpression => {
      get_leftmost_expression(InvocationExpressionSyntax(expression).expression())
    }
    SyntaxKind::ConditionalAccessExpression => {
      get_leftmost_expression(ConditionalAccessExpressionSyntax(expression).expression())
    }
    SyntaxKind::AwaitExpression => {
      get_leftmost_expression(AwaitExpressionSyntax(expression).expression())
    }
    _ => expression,
  }
}

fn should_flatten(parent_token: Token<'_>, node_token: Token<'_>) -> bool {
  get_precedence_of_token(parent_token) == get_precedence_of_token(node_token)
}

fn get_precedence(node: Node<'_>) -> i32 {
  if nodes::is_binary_expression(node.kind()) {
    get_precedence_of_token(BinaryExpressionSyntax(node).operator_token())
  } else {
    -1
  }
}

fn get_precedence_of_token(token: Token<'_>) -> i32 {
  match token.kind() {
    SyntaxKind::QuestionQuestionToken => 1,
    SyntaxKind::BarBarToken => 2,
    SyntaxKind::AmpersandAmpersandToken => 3,
    SyntaxKind::BarToken => 4,
    SyntaxKind::CaretToken => 5,
    SyntaxKind::AmpersandToken => 6,
    SyntaxKind::ExclamationEqualsToken => 7,
    SyntaxKind::EqualsEqualsToken => 8,
    SyntaxKind::LessThanToken
    | SyntaxKind::LessThanEqualsToken
    | SyntaxKind::GreaterThanToken
    | SyntaxKind::GreaterThanEqualsToken
    | SyntaxKind::IsKeyword
    | SyntaxKind::AsKeyword => 9,
    SyntaxKind::LessThanLessThanToken
    | SyntaxKind::GreaterThanGreaterThanToken
    | SyntaxKind::GreaterThanGreaterThanGreaterThanToken => 10,
    SyntaxKind::MinusToken | SyntaxKind::PlusToken => 11,
    SyntaxKind::AsteriskToken | SyntaxKind::SlashToken | SyntaxKind::PercentToken => 12,
    _ => 0,
  }
}
