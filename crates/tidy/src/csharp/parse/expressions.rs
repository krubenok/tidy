//! Expressions: Roslyn's `ParseSubExpression` and what it calls, with its decisions between casts, parenthesized
//! expressions, tuples and lambdas, and its queries and interpolated strings.

use super::lexer::Lexed;
use super::member_parts::{is_parameter_modifier_excluding_scoped, no_trivia_between};
use super::members::is_predefined_type;
use super::parser::{K, PResult, Parser, term};
use super::types::{ParseTypeMode, ScanTypeFlags, name_options};
use crate::csharp::syntax::Elem;

/// Roslyn's `Precedence`, from the loosest.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Precedence {
  /// Also assignments and lambdas.
  Expression,
  Conditional,
  Coalescing,
  ConditionalOr,
  ConditionalAnd,
  LogicalOr,
  LogicalXor,
  LogicalAnd,
  Equality,
  Relational,
  Shift,
  Additive,
  Multiplicative,
  Switch,
  Range,
  Unary,
  Cast,
  PointerIndirection,
  AddressOf,
  Primary,
}

/// Roslyn's `GetPrecedence`.
pub(super) fn precedence_of(kind: K) -> Precedence {
  use Precedence as P;
  match kind {
    K::QueryExpression
    | K::ParenthesizedLambdaExpression
    | K::SimpleLambdaExpression
    | K::AnonymousMethodExpression
    | K::ConditionalExpression => P::Expression,
    kind if is_assignment_expression(kind) => P::Expression,
    K::CoalesceExpression | K::ThrowExpression => P::Coalescing,
    K::LogicalOrExpression => P::ConditionalOr,
    K::LogicalAndExpression => P::ConditionalAnd,
    K::BitwiseOrExpression => P::LogicalOr,
    K::ExclusiveOrExpression => P::LogicalXor,
    K::BitwiseAndExpression => P::LogicalAnd,
    K::EqualsExpression | K::NotEqualsExpression => P::Equality,
    K::LessThanExpression
    | K::LessThanOrEqualExpression
    | K::GreaterThanExpression
    | K::GreaterThanOrEqualExpression
    | K::IsExpression
    | K::AsExpression
    | K::IsPatternExpression => P::Relational,
    K::SwitchExpression | K::WithExpression => P::Switch,
    K::LeftShiftExpression | K::RightShiftExpression | K::UnsignedRightShiftExpression => P::Shift,
    K::AddExpression | K::SubtractExpression => P::Additive,
    K::MultiplyExpression | K::DivideExpression | K::ModuloExpression => P::Multiplicative,
    K::UnaryPlusExpression
    | K::UnaryMinusExpression
    | K::BitwiseNotExpression
    | K::LogicalNotExpression
    | K::PreIncrementExpression
    | K::PreDecrementExpression
    | K::TypeOfExpression
    | K::SizeOfExpression
    | K::CheckedExpression
    | K::UncheckedExpression
    | K::UnsafeExpression
    | K::MakeRefExpression
    | K::RefValueExpression
    | K::RefTypeExpression
    | K::AwaitExpression
    | K::IndexExpression => P::Unary,
    K::CastExpression => P::Cast,
    K::PointerIndirectionExpression => P::PointerIndirection,
    K::AddressOfExpression => P::AddressOf,
    K::RangeExpression => P::Range,
    _ => P::Primary,
  }
}

fn is_assignment_expression(kind: K) -> bool {
  matches!(
    kind,
    K::SimpleAssignmentExpression
      | K::AddAssignmentExpression
      | K::SubtractAssignmentExpression
      | K::MultiplyAssignmentExpression
      | K::DivideAssignmentExpression
      | K::ModuloAssignmentExpression
      | K::AndAssignmentExpression
      | K::ExclusiveOrAssignmentExpression
      | K::OrAssignmentExpression
      | K::LeftShiftAssignmentExpression
      | K::RightShiftAssignmentExpression
      | K::UnsignedRightShiftAssignmentExpression
      | K::CoalesceAssignmentExpression
  )
}

/// Roslyn's `IsRightAssociative`.
fn is_right_associative(kind: K) -> bool {
  is_assignment_expression(kind) || kind == K::CoalesceExpression
}

/// Roslyn's `SyntaxFacts.GetPrefixUnaryExpression`.
fn prefix_unary_expression(token: K) -> K {
  match token {
    K::PlusToken => K::UnaryPlusExpression,
    K::MinusToken => K::UnaryMinusExpression,
    K::TildeToken => K::BitwiseNotExpression,
    K::ExclamationToken => K::LogicalNotExpression,
    K::PlusPlusToken => K::PreIncrementExpression,
    K::MinusMinusToken => K::PreDecrementExpression,
    K::AmpersandToken => K::AddressOfExpression,
    K::AsteriskToken => K::PointerIndirectionExpression,
    K::CaretToken => K::IndexExpression,
    _ => K::None,
  }
}

/// Roslyn's `SyntaxFacts.GetBinaryExpression`.
pub(super) fn binary_expression(token: K) -> K {
  match token {
    K::QuestionQuestionToken => K::CoalesceExpression,
    K::IsKeyword => K::IsExpression,
    K::AsKeyword => K::AsExpression,
    K::BarToken => K::BitwiseOrExpression,
    K::CaretToken => K::ExclusiveOrExpression,
    K::AmpersandToken => K::BitwiseAndExpression,
    K::EqualsEqualsToken => K::EqualsExpression,
    K::ExclamationEqualsToken => K::NotEqualsExpression,
    K::LessThanToken => K::LessThanExpression,
    K::LessThanEqualsToken => K::LessThanOrEqualExpression,
    K::GreaterThanToken => K::GreaterThanExpression,
    K::GreaterThanEqualsToken => K::GreaterThanOrEqualExpression,
    K::LessThanLessThanToken => K::LeftShiftExpression,
    K::GreaterThanGreaterThanToken => K::RightShiftExpression,
    K::GreaterThanGreaterThanGreaterThanToken => K::UnsignedRightShiftExpression,
    K::PlusToken => K::AddExpression,
    K::MinusToken => K::SubtractExpression,
    K::AsteriskToken => K::MultiplyExpression,
    K::SlashToken => K::DivideExpression,
    K::PercentToken => K::ModuloExpression,
    K::AmpersandAmpersandToken => K::LogicalAndExpression,
    K::BarBarToken => K::LogicalOrExpression,
    _ => K::None,
  }
}

/// Roslyn's `SyntaxFacts.GetAssignmentExpression`.
fn assignment_expression(token: K) -> K {
  match token {
    K::BarEqualsToken => K::OrAssignmentExpression,
    K::AmpersandEqualsToken => K::AndAssignmentExpression,
    K::CaretEqualsToken => K::ExclusiveOrAssignmentExpression,
    K::LessThanLessThanEqualsToken => K::LeftShiftAssignmentExpression,
    K::GreaterThanGreaterThanEqualsToken => K::RightShiftAssignmentExpression,
    K::GreaterThanGreaterThanGreaterThanEqualsToken => K::UnsignedRightShiftAssignmentExpression,
    K::PlusEqualsToken => K::AddAssignmentExpression,
    K::MinusEqualsToken => K::SubtractAssignmentExpression,
    K::AsteriskEqualsToken => K::MultiplyAssignmentExpression,
    K::SlashEqualsToken => K::DivideAssignmentExpression,
    K::PercentEqualsToken => K::ModuloAssignmentExpression,
    K::EqualsToken => K::SimpleAssignmentExpression,
    K::QuestionQuestionEqualsToken => K::CoalesceAssignmentExpression,
    _ => K::None,
  }
}

/// Roslyn's `IsInvalidSubExpression`.
fn is_invalid_sub_expression(kind: K) -> bool {
  matches!(
    kind,
    K::BreakKeyword
      | K::CaseKeyword
      | K::CatchKeyword
      | K::ConstKeyword
      | K::ContinueKeyword
      | K::DoKeyword
      | K::FinallyKeyword
      | K::ForKeyword
      | K::ForEachKeyword
      | K::GotoKeyword
      | K::IfKeyword
      | K::ElseKeyword
      | K::LockKeyword
      | K::ReturnKeyword
      | K::SwitchKeyword
      | K::TryKeyword
      | K::UsingKeyword
      | K::WhileKeyword
  )
}

/// Roslyn's `CanFollowCast`.
fn can_follow_cast(kind: K) -> bool {
  !matches!(
    kind,
    K::AsKeyword
      | K::IsKeyword
      | K::SemicolonToken
      | K::CloseParenToken
      | K::CloseBracketToken
      | K::OpenBraceToken
      | K::CloseBraceToken
      | K::CommaToken
      | K::EqualsToken
      | K::PlusEqualsToken
      | K::MinusEqualsToken
      | K::AsteriskEqualsToken
      | K::SlashEqualsToken
      | K::PercentEqualsToken
      | K::AmpersandEqualsToken
      | K::CaretEqualsToken
      | K::BarEqualsToken
      | K::LessThanLessThanEqualsToken
      | K::GreaterThanGreaterThanEqualsToken
      | K::GreaterThanGreaterThanGreaterThanEqualsToken
      | K::QuestionToken
      | K::ColonToken
      | K::BarBarToken
      | K::AmpersandAmpersandToken
      | K::BarToken
      | K::CaretToken
      | K::AmpersandToken
      | K::EqualsEqualsToken
      | K::ExclamationEqualsToken
      | K::LessThanToken
      | K::LessThanEqualsToken
      | K::GreaterThanToken
      | K::GreaterThanEqualsToken
      | K::QuestionQuestionEqualsToken
      | K::LessThanLessThanToken
      | K::GreaterThanGreaterThanToken
      | K::GreaterThanGreaterThanGreaterThanToken
      | K::PlusToken
      | K::MinusToken
      | K::AsteriskToken
      | K::SlashToken
      | K::PercentToken
      | K::PlusPlusToken
      | K::MinusMinusToken
      | K::OpenBracketToken
      | K::DotToken
      | K::MinusGreaterThanToken
      | K::QuestionQuestionToken
      | K::EndOfFileToken
      | K::SwitchKeyword
      | K::EqualsGreaterThanToken
  )
}

/// Roslyn's `SyntaxFacts.GetLiteralExpression`.
fn literal_expression(token: K) -> K {
  match token {
    K::StringLiteralToken
    | K::SingleLineRawStringLiteralToken
    | K::MultiLineRawStringLiteralToken => K::StringLiteralExpression,
    K::Utf8StringLiteralToken
    | K::Utf8SingleLineRawStringLiteralToken
    | K::Utf8MultiLineRawStringLiteralToken => K::Utf8StringLiteralExpression,
    K::CharacterLiteralToken => K::CharacterLiteralExpression,
    K::NumericLiteralToken => K::NumericLiteralExpression,
    K::NullKeyword => K::NullLiteralExpression,
    K::TrueKeyword => K::TrueLiteralExpression,
    K::FalseKeyword => K::FalseLiteralExpression,
    K::ArgListKeyword => K::ArgListExpression,
    _ => K::None,
  }
}

/// Roslyn's `IsTokenStartOfNewQueryClause` and the like: the contextual keywords of queries.
fn is_ordering_direction(kind: K) -> bool {
  matches!(kind, K::AscendingKeyword | K::DescendingKeyword)
}

impl Parser<'_> {
  // ───────────────────────────── predicates ─────────────────────────────

  /// Roslyn's `IsExpectedBinaryOperator`.
  pub(super) fn is_expected_binary_operator(&self, kind: K) -> bool {
    binary_expression(kind) != K::None
  }

  /// Roslyn's `IsExpectedAssignmentOperator`.
  pub(super) fn is_expected_assignment_operator(&self, kind: K) -> bool {
    assignment_expression(kind) != K::None
  }

  /// Roslyn's `CanStartExpression`.
  pub(super) fn can_start_expression(&mut self) -> bool {
    self.is_possible_expression_with(false, false)
  }

  /// Roslyn's `IsPossibleExpression`.
  pub(super) fn is_possible_expression(&mut self) -> bool {
    self.is_possible_expression_with(true, true)
  }

  fn is_possible_expression_with(&mut self, binary: bool, assignment: bool) -> bool {
    let kind = self.kind();
    match kind {
      K::TypeOfKeyword
      | K::DefaultKeyword
      | K::SizeOfKeyword
      | K::MakeRefKeyword
      | K::RefTypeKeyword
      | K::CheckedKeyword
      | K::UncheckedKeyword
      | K::UnsafeKeyword
      | K::RefValueKeyword
      | K::ArgListKeyword
      | K::BaseKeyword
      | K::FalseKeyword
      | K::ThisKeyword
      | K::TrueKeyword
      | K::NullKeyword
      | K::OpenParenToken
      | K::NumericLiteralToken
      | K::StringLiteralToken
      | K::Utf8StringLiteralToken
      | K::SingleLineRawStringLiteralToken
      | K::Utf8SingleLineRawStringLiteralToken
      | K::MultiLineRawStringLiteralToken
      | K::Utf8MultiLineRawStringLiteralToken
      | K::InterpolatedStringToken
      | K::InterpolatedStringStartToken
      | K::InterpolatedVerbatimStringStartToken
      | K::InterpolatedSingleLineRawStringStartToken
      | K::InterpolatedMultiLineRawStringStartToken
      | K::CharacterLiteralToken
      | K::NewKeyword
      | K::DelegateKeyword
      | K::ColonColonToken
      | K::ThrowKeyword
      | K::StackAllocKeyword
      | K::RefKeyword
      | K::OpenBracketToken => true,
      K::DotToken if self.is_at_dot_dot() => true,
      K::StaticKeyword => {
        self.is_possible_anonymous_method_expression()
          || self.is_possible_lambda_expression(Precedence::Expression)
      }
      K::IdentifierToken => self.is_true_identifier() || self.ckind() == K::FromKeyword,
      _ => {
        is_predefined_type(kind)
          || prefix_unary_expression(kind) != K::None
          || matches!(kind, K::PlusPlusToken | K::MinusMinusToken | K::ExclamationToken)
          || (binary && binary_expression(kind) != K::None)
          || (assignment && assignment_expression(kind) != K::None)
      }
    }
  }

  /// Roslyn's `IsPossibleAwaitExpressionStatement`, out of scripts.
  pub(super) fn is_possible_await_expression_statement(&self) -> bool {
    self.in_async && self.ckind() == K::AwaitKeyword
  }

  /// Roslyn's `IsAwaitExpression`.
  pub(super) fn is_await_expression(&self) -> bool {
    if self.ckind() != K::AwaitKeyword {
      return false;
    }
    if self.in_async {
      return true;
    }
    let next = self.peek(1);
    match next.kind {
      K::IdentifierToken => next.contextual != K::WithKeyword,
      K::NewKeyword
      | K::ThisKeyword
      | K::BaseKeyword
      | K::DelegateKeyword
      | K::TypeOfKeyword
      | K::CheckedKeyword
      | K::UncheckedKeyword
      | K::DefaultKeyword
      | K::TrueKeyword
      | K::FalseKeyword
      | K::StringLiteralToken
      | K::SingleLineRawStringLiteralToken
      | K::Utf8SingleLineRawStringLiteralToken
      | K::MultiLineRawStringLiteralToken
      | K::Utf8MultiLineRawStringLiteralToken
      | K::InterpolatedStringToken
      | K::Utf8StringLiteralToken
      | K::InterpolatedStringStartToken
      | K::InterpolatedVerbatimStringStartToken
      | K::InterpolatedSingleLineRawStringStartToken
      | K::InterpolatedMultiLineRawStringStartToken
      | K::NumericLiteralToken
      | K::NullKeyword
      | K::CharacterLiteralToken => true,
      _ => false,
    }
  }

  /// Roslyn's `IsAtDotDotToken`.
  pub(super) fn is_at_dot_dot(&self) -> bool {
    let first = self.cur();
    if first.kind != K::DotToken {
      return false;
    }
    let second = self.peek(1);
    second.kind == K::DotToken && no_trivia_between(first, second)
  }

  /// Roslyn's `EatDotDotToken`.
  pub(super) fn eat_dot_dot(&mut self) -> PResult<Elem> {
    let first = *self.cur();
    let second = *self.peek(1);
    self.seek(self.pos() + 2);
    let token = Lexed {
      kind: K::DotDotToken,
      contextual: K::DotDotToken,
      start: first.start,
      len: second.start + second.len - first.start,
      leading: first.leading,
      trailing: second.trailing,
      end: second.end,
      parts: 0,
      flags: (first.flags & crate::csharp::syntax::token_flags::LEADING_NON_WS)
        | (second.flags & crate::csharp::syntax::token_flags::TRAILING_COMMENT),
    };
    let elem = self.add_token(token, K::DotDotToken);
    let third = *self.cur();
    if third.kind == K::DotToken && no_trivia_between(&second, &third) {
      self.error("Unexpected '...'")?;
    }
    Ok(elem)
  }

  /// Whether a token's trailing trivia end its line.
  fn ends_line(&self, token: &Lexed) -> bool {
    (token.trailing..token.end).any(|at| self.tree.trivia[at as usize].kind == K::EndOfLineTrivia)
  }

  // ───────────────────────────── operators ─────────────────────────────

  /// Roslyn's `ParseExpressionCore`.
  pub(super) fn parse_expression_core(&mut self) -> PResult<Elem> {
    self.parse_sub_expression(Precedence::Expression)
  }

  /// Roslyn's `ParseSubExpression`.
  pub(super) fn parse_sub_expression(&mut self, precedence: Precedence) -> PResult<Elem> {
    self.enter()?;
    let result = self.parse_sub_expression_core(precedence);
    self.leave();
    result
  }

  fn parse_sub_expression_core(&mut self, precedence: Precedence) -> PResult<Elem> {
    let kind = self.kind();
    if is_invalid_sub_expression(kind) {
      self.error("Invalid expression term")?;
      return self.missing_identifier_name();
    }
    let left = self.parse_unary_or_primary_expression(precedence, kind)?;
    self.parse_expression_continued(left, precedence)
  }

  fn parse_unary_or_primary_expression(
    &mut self,
    precedence: Precedence,
    kind: K,
  ) -> PResult<Elem> {
    let unary = prefix_unary_expression(kind);
    if unary != K::None {
      let operator = self.eat();
      let operand = self.parse_sub_expression(precedence_of(unary))?;
      return Ok(self.node(unary, &[operator, operand]));
    }
    if self.is_at_dot_dot() {
      let operator = self.eat_dot_dot()?;
      let right = if self.can_start_expression() {
        self.parse_sub_expression(Precedence::Range)?
      } else {
        Elem::ABSENT
      };
      return Ok(self.node(K::RangeExpression, &[Elem::ABSENT, operator, right]));
    }
    if self.is_await_expression() {
      let keyword = self.eat_as(K::AwaitKeyword);
      let operand = self.parse_sub_expression(Precedence::Unary)?;
      return Ok(self.node(K::AwaitExpression, &[keyword, operand]));
    }
    if self.is_query_expression(false, false) {
      return self.parse_query_expression(precedence);
    }
    if self.ckind() == K::FromKeyword && self.in_query {
      self.error("Invalid expression term")?;
      self.eat();
      return self.missing_identifier_name();
    }
    if kind == K::ThrowKeyword {
      let keyword = self.eat();
      let operand = self.parse_sub_expression(Precedence::Coalescing)?;
      if precedence > Precedence::Coalescing {
        self.error("Invalid expression term 'throw'")?;
      }
      return Ok(self.node(K::ThrowExpression, &[keyword, operand]));
    }
    if self.is_possible_deconstruction_left(precedence) {
      return self.parse_declaration_expression(ParseTypeMode::Normal, false);
    }
    self.parse_primary_expression(precedence)
  }

  /// Roslyn's `ParseExpressionContinued`.
  pub(super) fn parse_expression_continued(
    &mut self,
    left: Elem,
    precedence: Precedence,
  ) -> PResult<Elem> {
    let mut current = left;
    loop {
      let (token, kind) = self.operator_kinds();
      if token == K::None {
        break;
      }
      let new = precedence_of(kind);
      if new < precedence || (new == precedence && !is_right_associative(kind)) {
        break;
      }
      let operator = self.eat_operator(token)?;
      let left_kind = self.kind_of(current);
      if new > precedence_of(left_kind) && left_kind == K::IsPatternExpression {
        self.error("Unexpected token")?;
      }
      current = match kind {
        K::AsExpression => {
          let ty = self.parse_type_mode(ParseTypeMode::AsExpression, 0)?;
          self.node(K::AsExpression, &[current, operator, ty])
        }
        K::IsExpression => self.parse_is_expression(current, operator)?,
        K::SwitchExpression => self.parse_switch_expression(current, operator)?,
        K::WithExpression => self.parse_with_expression(current, operator)?,
        K::RangeExpression => {
          let right = if self.can_start_expression() {
            self.parse_sub_expression(Precedence::Range)?
          } else {
            Elem::ABSENT
          };
          self.node(K::RangeExpression, &[current, operator, right])
        }
        kind if is_assignment_expression(kind) => {
          self.parse_assignment_expression(kind, current, operator)?
        }
        kind => {
          let right = self.parse_sub_expression(new)?;
          self.node(kind, &[current, operator, right])
        }
      };
    }
    if self.kind() == K::QuestionToken && precedence <= Precedence::Conditional {
      return self.parse_conditional_expression(current);
    }
    Ok(current)
  }

  /// Roslyn's `GetExpressionOperatorTokenKindAndExpressionKind`.
  fn operator_kinds(&self) -> (K, K) {
    if self.is_at_dot_dot() {
      return (K::DotDotToken, K::RangeExpression);
    }
    let mut token = self.ckind();
    if token == K::GreaterThanToken {
      token = self.merged_operator_kind();
    }
    let binary = binary_expression(token);
    if binary != K::None {
      return (token, binary);
    }
    let assignment = assignment_expression(token);
    if assignment != K::None {
      return (token, assignment);
    }
    if token == K::SwitchKeyword && self.peek_kind(1) == K::OpenBraceToken {
      return (token, K::SwitchExpression);
    }
    if token == K::WithKeyword && self.peek_kind(1) == K::OpenBraceToken {
      return (token, K::WithExpression);
    }
    (K::None, K::None)
  }

  /// Roslyn's `EatExpressionOperatorToken`.
  fn eat_operator(&mut self, token: K) -> PResult<Elem> {
    if token == K::DotDotToken {
      return self.eat_dot_dot();
    }
    Ok(self.eat_merged(token))
  }

  /// Roslyn's `ParseAssignmentExpression`.
  fn parse_assignment_expression(&mut self, kind: K, left: Elem, operator: Elem) -> PResult<Elem> {
    let right = if kind == K::SimpleAssignmentExpression
      && self.kind() == K::RefKeyword
      && !self.is_possible_lambda_expression(Precedence::Expression)
    {
      let keyword = self.eat();
      let expression = self.parse_expression_core()?;
      self.node(K::RefExpression, &[keyword, expression])
    } else {
      self.parse_sub_expression(Precedence::Expression)?
    };
    Ok(self.node(kind, &[left, operator, right]))
  }

  /// The `consumeConditionalExpression` of `ParseExpressionContinued`.
  fn parse_conditional_expression(&mut self, condition: Elem) -> PResult<Elem> {
    let question = self.eat();
    let after_question = self.reset_point();
    let first_node = self.tree.nodes.len();
    let mut when_true = self.parse_possible_ref_expression()?;
    if self.kind() != K::ColonToken
      && !self.force_conditional_access
      && self.contains_ternary_collection(first_node)
    {
      self.reset(&after_question);
      self.force_conditional_access = true;
      let retry = self.parse_possible_ref_expression();
      self.force_conditional_access = false;
      when_true = retry?;
      if self.kind() != K::ColonToken {
        self.reset(&after_question);
        when_true = self.parse_possible_ref_expression()?;
      }
    }
    let colon = self.expect(K::ColonToken)?;
    let when_false = self.parse_possible_ref_expression()?;
    self.release(after_question)?;
    Ok(self.node(K::ConditionalExpression, &[condition, question, when_true, colon, when_false]))
  }

  /// The `containsTernaryCollectionToReinterpret` of `ParseExpressionContinued`, over the nodes made since `first`.
  fn contains_ternary_collection(&self, first: usize) -> bool {
    (first..self.tree.nodes.len()).any(|node| {
      let data = &self.tree.nodes[node];
      if data.kind != K::ConditionalExpression {
        return false;
      }
      let when_true = self.tree.slots[data.first_slot as usize + 2];
      self
        .first_token(when_true)
        .is_some_and(|token| self.tree.tokens[token as usize].kind == K::OpenBracketToken)
    })
  }

  /// Roslyn's `ParseDeclarationExpression`.
  fn parse_declaration_expression(&mut self, mode: ParseTypeMode, scoped: bool) -> PResult<Elem> {
    let scoped = if scoped { self.expect_contextual(K::ScopedKeyword)? } else { Elem::ABSENT };
    let mut ty = self.parse_type_mode(mode, 0)?;
    if !scoped.is_absent() {
      ty = self.node(K::ScopedType, &[scoped, ty]);
    }
    let designation = self.parse_designation(false)?;
    Ok(self.node(K::DeclarationExpression, &[ty, designation]))
  }

  /// Roslyn's `ParseIsExpression`.
  fn parse_is_expression(&mut self, left: Elem, operator: Elem) -> PResult<Elem> {
    let node = self.parse_type_or_pattern_for_is_operator()?;
    if super::patterns::is_pattern_kind(self.kind_of(node)) {
      return Ok(self.node(K::IsPatternExpression, &[left, operator, node]));
    }
    Ok(self.node(K::IsExpression, &[left, operator, node]))
  }

  // ───────────────────────────── declarations ─────────────────────────────

  /// Roslyn's `ParseExpressionOrDeclaration`.
  pub(super) fn parse_expression_or_declaration(
    &mut self,
    mode: ParseTypeMode,
    permit_tuple: bool,
  ) -> PResult<Elem> {
    match self.is_possible_declaration_expression(mode, permit_tuple) {
      Some(scoped) => self.parse_declaration_expression(mode, scoped),
      None => self.parse_sub_expression(Precedence::Expression),
    }
  }

  /// Roslyn's `IsPossibleDeclarationExpression`: whether it is, and is scoped.
  fn is_possible_declaration_expression(
    &mut self,
    mode: ParseTypeMode,
    permit_tuple: bool,
  ) -> Option<bool> {
    if self.in_async && self.ckind() == K::AwaitKeyword {
      return None;
    }
    self.lookahead(|p| {
      if p.ckind() == K::ScopedKeyword {
        let start = p.checkpoint();
        p.skip();
        if p.scan_type(false) != ScanTypeFlags::NotType && p.kind() == K::IdentifierToken {
          match mode {
            ParseTypeMode::FirstElementOfPossibleTupleLiteral => {
              if p.peek_kind(1) == K::CommaToken {
                return Some(true);
              }
            }
            ParseTypeMode::AfterTupleComma => {
              if matches!(p.peek_kind(1), K::CommaToken | K::CloseParenToken) {
                return Some(true);
              }
            }
            _ => return Some(true),
          }
        }
        p.rewind(&start);
      }
      let var = p.is_var_type();
      let (scan, last) = p.scan_type_last(mode);
      if scan == ScanTypeFlags::NotType {
        return None;
      }
      if !p.scan_designation(permit_tuple && (var || is_predefined_type(last))) {
        return None;
      }
      let possible = match mode {
        ParseTypeMode::FirstElementOfPossibleTupleLiteral => p.kind() == K::CommaToken,
        ParseTypeMode::AfterTupleComma => matches!(p.kind(), K::CommaToken | K::CloseParenToken),
        _ => true,
      };
      possible.then_some(false)
    })
  }

  /// Roslyn's `IsVarType`.
  fn is_var_type(&self) -> bool {
    self.kind() == K::IdentifierToken
      && self.ckind() == K::VarKeyword
      && !matches!(
        self.peek_kind(1),
        K::DotToken
          | K::ColonColonToken
          | K::OpenBracketToken
          | K::AsteriskToken
          | K::QuestionToken
          | K::LessThanToken
      )
  }

  /// Roslyn's `ScanDesignation`.
  pub(super) fn scan_designation(&mut self, permit_tuple: bool) -> bool {
    if self.out_of_stack() {
      return false;
    }
    match self.kind() {
      K::IdentifierToken => {
        let result = self.is_true_identifier();
        self.skip();
        result
      }
      K::OpenParenToken if permit_tuple => {
        let mut comma = false;
        loop {
          self.skip();
          if !self.scan_designation(true) {
            return false;
          }
          match self.kind() {
            K::CloseParenToken => {
              self.skip();
              return comma;
            }
            K::CommaToken => comma = true,
            _ => return false,
          }
        }
      }
      _ => false,
    }
  }

  /// Roslyn's `ParseDesignation`.
  pub(super) fn parse_designation(&mut self, for_pattern: bool) -> PResult<Elem> {
    if self.kind() != K::OpenParenToken {
      return self.parse_simple_designation();
    }
    self.enter()?;
    let result = (|| {
      let open = self.eat();
      let mark = self.mark();
      let done = if for_pattern {
        self.kind() == K::CloseParenToken
      } else {
        let designation = self.parse_designation(false)?;
        self.push(designation);
        let comma = self.expect(K::CommaToken)?;
        self.push(comma);
        false
      };
      if !done {
        loop {
          let designation = self.parse_designation(for_pattern)?;
          self.push(designation);
          if self.kind() != K::CommaToken {
            break;
          }
          let comma = self.eat();
          self.push(comma);
        }
      }
      let variables = self.list(mark);
      let close = self.expect(K::CloseParenToken)?;
      Ok(self.node(K::ParenthesizedVariableDesignation, &[open, variables, close]))
    })();
    self.leave();
    result
  }

  /// Roslyn's `ParseSimpleDesignation`.
  pub(super) fn parse_simple_designation(&mut self) -> PResult<Elem> {
    if self.ckind() == K::UnderscoreToken {
      let underscore = self.eat_as(K::UnderscoreToken);
      return Ok(self.node(K::DiscardDesignation, &[underscore]));
    }
    let identifier = self.expect(K::IdentifierToken)?;
    Ok(self.node(K::SingleVariableDesignation, &[identifier]))
  }

  /// Roslyn's `ParseWhenClause`.
  pub(super) fn parse_when_clause(&mut self, precedence: Precedence) -> PResult<Elem> {
    if self.ckind() != K::WhenKeyword {
      return Ok(Elem::ABSENT);
    }
    let when = self.eat_as(K::WhenKeyword);
    let condition = self.parse_sub_expression(precedence)?;
    Ok(self.node(K::WhenClause, &[when, condition]))
  }

  /// Roslyn's `IsPossibleDeconstructionLeft`.
  fn is_possible_deconstruction_left(&mut self, precedence: Precedence) -> bool {
    if precedence > Precedence::Expression
      || !((self.kind() == K::IdentifierToken && self.ckind() == K::VarKeyword)
        || is_predefined_type(self.kind()))
    {
      return false;
    }
    self.lookahead(|p| {
      p.skip();
      p.kind() == K::OpenParenToken && p.scan_designator() && p.kind() == K::EqualsToken
    })
  }

  /// Roslyn's `ScanDesignator`.
  fn scan_designator(&mut self) -> bool {
    if self.out_of_stack() {
      return false;
    }
    match self.kind() {
      K::IdentifierToken => {
        if !self.is_true_identifier() {
          return false;
        }
        self.skip();
        true
      }
      K::OpenParenToken => loop {
        self.skip();
        if !self.scan_designator() {
          return false;
        }
        match self.kind() {
          K::CommaToken => {}
          K::CloseParenToken => {
            self.skip();
            return true;
          }
          _ => return false,
        }
      },
      _ => false,
    }
  }

  // ───────────────────────────── primary expressions ─────────────────────────────

  /// Roslyn's `ParsePrimaryExpression`.
  fn parse_primary_expression(&mut self, precedence: Precedence) -> PResult<Elem> {
    let expression = self.parse_primary_expression_without_postfix(precedence)?;
    self.parse_postfix_expression(expression)
  }

  fn parse_primary_expression_without_postfix(&mut self, precedence: Precedence) -> PResult<Elem> {
    let kind = self.kind();
    match kind {
      K::TypeOfKeyword => {
        let keyword = self.eat();
        let open = self.expect(K::OpenParenToken)?;
        let ty = self.parse_type_or_void()?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(K::TypeOfExpression, &[keyword, open, ty, close]))
      }
      K::DefaultKeyword => {
        let keyword = self.eat();
        if self.kind() != K::OpenParenToken {
          return Ok(self.node(K::DefaultLiteralExpression, &[keyword]));
        }
        let open = self.eat();
        let ty = self.parse_type(0)?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(K::DefaultExpression, &[keyword, open, ty, close]))
      }
      K::SizeOfKeyword => {
        let keyword = self.eat();
        let open = self.expect(K::OpenParenToken)?;
        let ty = self.parse_type(0)?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(K::SizeOfExpression, &[keyword, open, ty, close]))
      }
      K::MakeRefKeyword
      | K::RefTypeKeyword
      | K::CheckedKeyword
      | K::UncheckedKeyword
      | K::UnsafeKeyword => {
        let node = match kind {
          K::MakeRefKeyword => K::MakeRefExpression,
          K::RefTypeKeyword => K::RefTypeExpression,
          K::CheckedKeyword => K::CheckedExpression,
          K::UncheckedKeyword => K::UncheckedExpression,
          _ => K::UnsafeExpression,
        };
        let keyword = self.eat();
        let open = self.expect(K::OpenParenToken)?;
        let expression = self.parse_expression_core()?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(node, &[keyword, open, expression, close]))
      }
      K::RefValueKeyword => {
        let keyword = self.eat();
        let open = self.expect(K::OpenParenToken)?;
        let expression = self.parse_sub_expression(Precedence::Expression)?;
        let comma = self.expect(K::CommaToken)?;
        let ty = self.parse_type(0)?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(K::RefValueExpression, &[keyword, open, expression, comma, ty, close]))
      }
      K::ColonColonToken => {
        self.error("Identifier expected")?;
        self.parse_alias_qualified_name(name_options::IN_EXPRESSION)
      }
      K::EqualsGreaterThanToken => self.parse_lambda_expression(),
      K::StaticKeyword => {
        if self.is_possible_anonymous_method_expression() {
          self.parse_anonymous_method_expression()
        } else if self.is_possible_lambda_expression(precedence) {
          self.parse_lambda_expression()
        } else {
          self.error("Invalid expression term 'static'")?;
          self.eat();
          self.missing_identifier_name()
        }
      }
      K::IdentifierToken => {
        if !self.is_true_identifier() {
          self.error("Invalid expression term")?;
          self.eat();
          return self.missing_identifier_name();
        }
        if self.is_possible_anonymous_method_expression() {
          return self.parse_anonymous_method_expression();
        }
        if self.is_possible_lambda_expression(precedence) {
          let lambda = self.try_parse_lambda_expression()?;
          if !lambda.is_absent() {
            return Ok(lambda);
          }
        }
        if self.is_possible_deconstruction_left(precedence) {
          return self.parse_declaration_expression(ParseTypeMode::Normal, false);
        }
        if self.ckind() == K::FieldKeyword
          && self.in_field_keyword
          && self.peek_kind(1) != K::ColonColonToken
        {
          let keyword = self.eat_as(K::FieldKeyword);
          return Ok(self.node(K::FieldExpression, &[keyword]));
        }
        self.parse_alias_qualified_name(name_options::IN_EXPRESSION)
      }
      K::OpenBracketToken => {
        if self.is_possible_lambda_expression(precedence) {
          self.parse_lambda_expression()
        } else {
          self.parse_collection_expression()
        }
      }
      K::ThisKeyword => {
        let token = self.eat();
        Ok(self.node(K::ThisExpression, &[token]))
      }
      K::BaseKeyword => {
        let token = self.eat();
        Ok(self.node(K::BaseExpression, &[token]))
      }
      K::ArgListKeyword
      | K::FalseKeyword
      | K::TrueKeyword
      | K::NullKeyword
      | K::NumericLiteralToken
      | K::StringLiteralToken
      | K::Utf8StringLiteralToken
      | K::CharacterLiteralToken
      | K::SingleLineRawStringLiteralToken
      | K::Utf8SingleLineRawStringLiteralToken
      | K::MultiLineRawStringLiteralToken
      | K::Utf8MultiLineRawStringLiteralToken => {
        let token = self.eat();
        Ok(self.node(literal_expression(kind), &[token]))
      }
      K::InterpolatedStringToken => self.parse_interpolated_string(),
      K::OpenParenToken => {
        if self.is_possible_lambda_expression(precedence) {
          let lambda = self.try_parse_lambda_expression()?;
          if !lambda.is_absent() {
            return Ok(lambda);
          }
        }
        self.parse_cast_or_paren_expression_or_tuple()
      }
      K::NewKeyword => self.parse_new_expression(),
      K::StackAllocKeyword => self.parse_stackalloc_expression(),
      K::DelegateKeyword => {
        if self.is_possible_lambda_expression(precedence) {
          self.parse_lambda_expression()
        } else {
          self.parse_anonymous_method_expression()
        }
      }
      K::RefKeyword => {
        if self.is_possible_lambda_expression(precedence) {
          return self.parse_lambda_expression();
        }
        self.error("Invalid expression term 'ref'")?;
        let keyword = self.eat();
        let expression = self.parse_expression_core()?;
        Ok(self.node(K::RefExpression, &[keyword, expression]))
      }
      _ => {
        if is_predefined_type(kind) {
          if self.is_possible_lambda_expression(precedence) {
            return self.parse_lambda_expression();
          }
          let token = self.eat();
          let ty = self.node(K::PredefinedType, &[token]);
          if self.kind() != K::DotToken || kind == K::VoidKeyword {
            self.error("Invalid expression term")?;
          }
          return Ok(ty);
        }
        self.error(if kind == K::EndOfFileToken {
          "Expression expected"
        } else {
          "Invalid expression term"
        })?;
        self.missing_identifier_name()
      }
    }
  }

  /// The `parsePostFixExpression` of `ParsePrimaryExpression`.
  fn parse_postfix_expression(&mut self, expression: Elem) -> PResult<Elem> {
    let mut expression = expression;
    loop {
      expression = match self.kind() {
        K::OpenParenToken => {
          let arguments = self.parse_parenthesized_argument_list()?;
          self.node(K::InvocationExpression, &[expression, arguments])
        }
        K::OpenBracketToken => {
          let arguments = self.parse_bracketed_argument_list()?;
          self.node(K::ElementAccessExpression, &[expression, arguments])
        }
        K::PlusPlusToken => {
          let operator = self.eat();
          self.node(K::PostIncrementExpression, &[expression, operator])
        }
        K::MinusMinusToken => {
          let operator = self.eat();
          self.node(K::PostDecrementExpression, &[expression, operator])
        }
        K::ColonColonToken => {
          self.error("Unexpected '::'")?;
          self.eat();
          expression
        }
        K::MinusGreaterThanToken => {
          let operator = self.eat();
          let name = self.parse_simple_name(name_options::IN_EXPRESSION)?;
          self.node(K::PointerMemberAccessExpression, &[expression, operator, name])
        }
        K::DotToken if !self.is_at_dot_dot() => {
          let dot = *self.cur();
          if self.ends_line(&dot)
            && self.peek_kind(1) == K::IdentifierToken
            && self.peek_ckind(2) == K::IdentifierToken
          {
            let operator = self.eat();
            self.error("Identifier expected")?;
            let name = self.missing_identifier_name()?;
            return Ok(self.node(K::SimpleMemberAccessExpression, &[expression, operator, name]));
          }
          let operator = self.eat();
          let name = self.parse_simple_name(name_options::IN_EXPRESSION)?;
          self.node(K::SimpleMemberAccessExpression, &[expression, operator, name])
        }
        K::QuestionToken => match self.try_parse_conditional_access(expression)? {
          Some(access) => access,
          None => return Ok(expression),
        },
        K::ExclamationToken => {
          let operator = self.eat();
          self.node(K::SuppressNullableWarningExpression, &[expression, operator])
        }
        _ => return Ok(expression),
      };
    }
  }

  /// Roslyn's `TryParseConditionalAccessExpression`.
  fn try_parse_conditional_access(&mut self, expression: Elem) -> PResult<Option<Elem>> {
    if self.kind() != K::QuestionToken {
      return Ok(None);
    }
    let next = *self.peek(1);
    let binding = if next.kind == K::DotToken
      && !(self.peek_kind(2) == K::DotToken && no_trivia_between(&next, self.peek(2)))
    {
      let question = self.eat();
      let dot = self.eat();
      let name = self.parse_simple_name(name_options::IN_EXPRESSION)?;
      (question, self.node(K::MemberBindingExpression, &[dot, name]))
    } else if next.kind == K::OpenBracketToken
      && (self.force_conditional_access
        || self.lookahead(|p| {
          p.skip();
          p.parse_possible_ref_expression().is_ok() && p.kind() != K::ColonToken
        }))
    {
      let question = self.eat();
      let arguments = self.parse_bracketed_argument_list()?;
      (question, self.node(K::ElementBindingExpression, &[arguments]))
    } else {
      return Ok(None);
    };
    let (question, binding) = binding;
    let when_not_null = self.parse_when_not_null(binding)?;
    Ok(Some(self.node(K::ConditionalAccessExpression, &[expression, question, when_not_null])))
  }

  /// The `parseWhenNotNull` of `TryParseConditionalAccessExpression`.
  fn parse_when_not_null(&mut self, expression: Elem) -> PResult<Elem> {
    let mut expression = expression;
    loop {
      let point = self.checkpoint();
      let before = expression;
      while self.kind() == K::ExclamationToken {
        let operator = self.eat();
        expression = self.node(K::SuppressNullableWarningExpression, &[expression, operator]);
      }
      match self.kind() {
        K::OpenParenToken => {
          let arguments = self.parse_parenthesized_argument_list()?;
          expression = self.node(K::InvocationExpression, &[expression, arguments]);
          continue;
        }
        K::OpenBracketToken => {
          let arguments = self.parse_bracketed_argument_list()?;
          expression = self.node(K::ElementAccessExpression, &[expression, arguments]);
          continue;
        }
        K::DotToken => {
          let operator = self.eat();
          let name = self.parse_simple_name(name_options::IN_EXPRESSION)?;
          expression = self.node(K::SimpleMemberAccessExpression, &[expression, operator, name]);
          continue;
        }
        _ => {}
      }
      if let Some(access) = self.try_parse_conditional_access(expression)? {
        return Ok(access);
      }
      let (token, kind) = self.operator_kinds();
      if assignment_expression(token) != K::None {
        let operator = self.eat_operator(token)?;
        return self.parse_assignment_expression(kind, expression, operator);
      }
      self.rewind(&point);
      return Ok(before);
    }
  }

  // ───────────────────────────── arguments ─────────────────────────────

  /// Roslyn's `ParseParenthesizedArgumentList`.
  pub(super) fn parse_parenthesized_argument_list(&mut self) -> PResult<Elem> {
    let (open, arguments, close) =
      self.parse_argument_list(K::OpenParenToken, K::CloseParenToken)?;
    Ok(self.node(K::ArgumentList, &[open, arguments, close]))
  }

  /// Roslyn's `ParseBracketedArgumentList`.
  pub(super) fn parse_bracketed_argument_list(&mut self) -> PResult<Elem> {
    let (open, arguments, close) =
      self.parse_argument_list(K::OpenBracketToken, K::CloseBracketToken)?;
    Ok(self.node(K::BracketedArgumentList, &[open, arguments, close]))
  }

  fn parse_argument_list(&mut self, open: K, close: K) -> PResult<(Elem, Elem, Elem)> {
    let indexer = open == K::OpenBracketToken;
    let open = self.eat_bracket(open)?;
    let save = self.term;
    self.term |= term::IS_END_OF_ARGUMENT_LIST;
    let arguments = if self.kind() != close && self.kind() != K::SemicolonToken {
      self.parse_comma_list(
        close,
        false,
        false,
        |p| p.is_possible_argument_expression(),
        move |p| p.parse_argument_expression(indexer),
      )
    } else if indexer && self.kind() == close {
      let mark = self.mark();
      self.parse_argument_expression(indexer).map(|argument| {
        self.push(argument);
        self.list(mark)
      })
    } else {
      Ok(Elem::ABSENT)
    };
    self.term = save;
    let arguments = arguments?;
    let close = self.eat_bracket(close)?;
    Ok((open, arguments, close))
  }

  /// A `(` or `[`, or `)` or `]`, as `kind`: an error if it is the other.
  fn eat_bracket(&mut self, kind: K) -> PResult<Elem> {
    let current = self.kind();
    let other = matches!(
      (kind, current),
      (K::OpenParenToken, K::OpenBracketToken)
        | (K::OpenBracketToken, K::OpenParenToken)
        | (K::CloseParenToken, K::CloseBracketToken)
        | (K::CloseBracketToken, K::CloseParenToken)
    );
    if other {
      self.error("Unexpected token")?;
      return Ok(self.eat_as(kind));
    }
    self.expect(kind)
  }

  /// Roslyn's `IsPossibleArgumentExpression`.
  fn is_possible_argument_expression(&mut self) -> bool {
    matches!(self.kind(), K::RefKeyword | K::OutKeyword | K::InKeyword)
      || self.is_possible_expression()
  }

  /// Roslyn's `ParseArgumentExpression`.
  fn parse_argument_expression(&mut self, indexer: bool) -> PResult<Elem> {
    let name_colon = if self.kind() == K::IdentifierToken && self.peek_kind(1) == K::ColonToken {
      let name = self.parse_identifier_name()?;
      let colon = self.eat();
      self.node(K::NameColon, &[name, colon])
    } else {
      Elem::ABSENT
    };
    let ref_kind = if matches!(self.kind(), K::RefKeyword | K::OutKeyword | K::InKeyword)
      && !(self.kind() == K::RefKeyword
        && self.is_possible_lambda_expression(Precedence::Expression))
    {
      self.eat()
    } else {
      Elem::ABSENT
    };
    let expression = if (indexer && matches!(self.kind(), K::CommaToken | K::CloseBracketToken))
      || self.kind() == K::CommaToken
    {
      self.error("Value expected")?;
      self.missing_identifier_name()?
    } else if self.kind_of(ref_kind) == K::OutKeyword {
      self.parse_expression_or_declaration(ParseTypeMode::Normal, false)?
    } else {
      self.parse_sub_expression(Precedence::Expression)?
    };
    Ok(self.node(K::Argument, &[name_colon, ref_kind, expression]))
  }

  // ───────────────────────────── casts, parentheses and tuples ─────────────────────────────

  /// Roslyn's `ParseCastOrParenExpressionOrTuple`.
  fn parse_cast_or_paren_expression_or_tuple(&mut self) -> PResult<Elem> {
    let cast =
      self.lookahead(|p| p.scan_cast(false, false) && !p.is_current_token_query_keyword_in_query());
    if cast {
      let open = self.eat();
      let ty = self.parse_type(0)?;
      let close = self.expect(K::CloseParenToken)?;
      let expression = self.parse_sub_expression(Precedence::Cast)?;
      return Ok(self.node(K::CastExpression, &[open, ty, close, expression]));
    }
    let open = self.eat();
    let expression = self
      .parse_expression_or_declaration(ParseTypeMode::FirstElementOfPossibleTupleLiteral, true)?;
    if self.kind() == K::CommaToken {
      let argument = self.node(K::Argument, &[Elem::ABSENT, Elem::ABSENT, expression]);
      return self.parse_tuple_expression_tail(open, argument);
    }
    if self.kind_of(expression) == K::IdentifierName && self.kind() == K::ColonToken {
      let colon = self.eat();
      let name_colon = self.node(K::NameColon, &[expression, colon]);
      let value = self
        .parse_expression_or_declaration(ParseTypeMode::FirstElementOfPossibleTupleLiteral, true)?;
      let argument = self.node(K::Argument, &[name_colon, Elem::ABSENT, value]);
      return self.parse_tuple_expression_tail(open, argument);
    }
    let close = self.expect(K::CloseParenToken)?;
    Ok(self.node(K::ParenthesizedExpression, &[open, expression, close]))
  }

  /// Roslyn's `ParseTupleExpressionTail`.
  fn parse_tuple_expression_tail(&mut self, open: Elem, first: Elem) -> PResult<Elem> {
    let mark = self.mark();
    self.push(first);
    let mut count = 1;
    while self.kind() == K::CommaToken {
      let comma = self.eat();
      self.push(comma);
      let expression =
        self.parse_expression_or_declaration(ParseTypeMode::AfterTupleComma, true)?;
      let argument =
        if self.kind_of(expression) == K::IdentifierName && self.kind() == K::ColonToken {
          let colon = self.eat();
          let name_colon = self.node(K::NameColon, &[expression, colon]);
          let value = self.parse_expression_or_declaration(ParseTypeMode::AfterTupleComma, true)?;
          self.node(K::Argument, &[name_colon, Elem::ABSENT, value])
        } else {
          self.node(K::Argument, &[Elem::ABSENT, Elem::ABSENT, expression])
        };
      self.push(argument);
      count += 1;
    }
    if count < 2 {
      self.error("Tuple must contain at least two elements")?;
    }
    let arguments = self.list(mark);
    let close = self.expect(K::CloseParenToken)?;
    Ok(self.node(K::TupleExpression, &[open, arguments, close]))
  }

  /// Roslyn's `ScanCast`, which moves on.
  pub(super) fn scan_cast(&mut self, for_pattern: bool, in_switch_arm: bool) -> bool {
    if self.kind() != K::OpenParenToken {
      return false;
    }
    self.skip();
    let ty = self.scan_type(for_pattern);
    if ty == ScanTypeFlags::NotType || self.kind() != K::CloseParenToken {
      return false;
    }
    self.skip();
    if for_pattern && self.kind() == K::IdentifierToken {
      if self.is_binary_pattern() {
        return false;
      }
      return !(in_switch_arm && self.ckind() == K::WhenKeyword);
    }
    match ty {
      ScanTypeFlags::PointerOrMultiplication
      | ScanTypeFlags::NullableType
      | ScanTypeFlags::MustBeType
      | ScanTypeFlags::AliasQualifiedName => {
        !for_pattern
          || match self.kind() {
            K::PlusToken | K::MinusToken | K::AmpersandToken | K::AsteriskToken => true,
            K::DotToken if self.is_at_dot_dot() => true,
            kind => can_follow_cast(kind),
          }
      }
      ScanTypeFlags::GenericTypeOrMethod | ScanTypeFlags::TupleType => {
        self.kind() == K::OpenBracketToken || can_follow_cast(self.kind())
      }
      ScanTypeFlags::GenericTypeOrExpression | ScanTypeFlags::NonGenericTypeOrExpression => {
        (self.kind() == K::OpenBracketToken && self.peek_kind(1) == K::CloseBracketToken)
          || can_follow_cast(self.kind())
      }
      ScanTypeFlags::NotType => false,
    }
  }

  /// The `isBinaryPattern` of `ScanCast`.
  fn is_binary_pattern(&mut self) -> bool {
    let is_keyword = |p: &Self| matches!(p.ckind(), K::OrKeyword | K::AndKeyword);
    if !is_keyword(self) {
      return false;
    }
    let mut operator = true;
    self.skip();
    while is_keyword(self) {
      operator = !operator;
      self.skip();
    }
    operator == self.is_possible_subpattern_element()
  }

  // ───────────────────────────── lambdas and anonymous methods ─────────────────────────────

  /// Roslyn's `IsPossibleAnonymousMethodExpression`.
  fn is_possible_anonymous_method_expression(&self) -> bool {
    let mut index = 0;
    while self.peek_kind(index) == K::StaticKeyword || self.peek_ckind(index) == K::AsyncKeyword {
      index += 1;
      if self.peek_kind(index) == K::EndOfFileToken {
        break;
      }
    }
    self.peek_kind(index) == K::DelegateKeyword && self.peek_kind(index + 1) != K::AsteriskToken
  }

  /// Roslyn's `IsPossibleLambdaExpression`.
  pub(super) fn is_possible_lambda_expression(&mut self, precedence: Precedence) -> bool {
    if precedence > Precedence::Expression {
      return false;
    }
    if self.peek_kind(1) == K::EqualsGreaterThanToken {
      return true;
    }
    // A plain identifier is a lambda's only if a type, and then `(`, can follow it.
    if self.kind() == K::IdentifierToken
      && !matches!(self.ckind(), K::AsyncKeyword | K::PartialKeyword)
      && !matches!(
        self.peek_kind(1),
        K::DotToken
          | K::ColonColonToken
          | K::LessThanToken
          | K::QuestionToken
          | K::AsteriskToken
          | K::OpenBracketToken
          | K::OpenParenToken
      )
    {
      return false;
    }
    self.lookahead(|p| {
      if p.kind() == K::OpenBracketToken {
        let Ok(attributes) = p.parse_attribute_declarations(true) else { return false };
        let count = p.slot_count(attributes);
        if count > 0 {
          let last = p.slot(attributes, count - 1);
          if p.is_missing_token(p.slot(last, 3)) {
            return false;
          }
        }
      }
      if (p.kind() == K::StaticKeyword || matches!(p.ckind(), K::AsyncKeyword | K::PartialKeyword))
        && p.is_unambiguous_anonymous_function_modifier_list_followed_by_open_paren()
      {
        return true;
      }
      let mut seen_static = false;
      if p.kind() == K::StaticKeyword {
        p.skip();
        seen_static = true;
      } else if p.ckind() == K::AsyncKeyword && p.peek_kind(1) == K::StaticKeyword {
        p.skip();
        p.skip();
        seen_static = true;
      }
      if seen_static && matches!(p.kind(), K::EqualsGreaterThanToken | K::OpenParenToken) {
        return true;
      }
      if p.kind() == K::IdentifierToken && p.peek_kind(1) == K::EqualsGreaterThanToken {
        return true;
      }
      if p.ckind() == K::AsyncKeyword && p.is_anonymous_function_async_modifier() {
        p.skip();
      }
      let start = p.checkpoint();
      let scan = p.scan_type(false);
      if scan == ScanTypeFlags::NotType || p.kind() != K::OpenParenToken {
        p.rewind(&start);
      }
      if p.kind() == K::IdentifierToken && p.peek_kind(1) == K::EqualsGreaterThanToken {
        return true;
      }
      if p.kind() != K::OpenParenToken {
        return false;
      }
      p.scan_parenthesized_lambda(precedence)
    })
  }

  /// Roslyn's `ScanParenthesizedLambda`.
  fn scan_parenthesized_lambda(&mut self, precedence: Precedence) -> bool {
    self.scan_simple_parenthesized_lambda(precedence)
      || self.scan_explicitly_typed_lambda(precedence)
  }

  /// Roslyn's `ScanImplicitlyTypedLambdaOrSimpleExplicitlyTypedParenthesizedLambda`.
  fn scan_simple_parenthesized_lambda(&self, precedence: Precedence) -> bool {
    if precedence > Precedence::Expression {
      return false;
    }
    let mut index = 1;
    loop {
      let token = *self.peek(index);
      index += 1;
      if self.is_true_identifier_token(&token)
        || token.kind == K::CommaToken
        || is_parameter_modifier_excluding_scoped(token.kind)
        || token.contextual == K::ScopedKeyword
      {
        if token.kind == K::EndOfFileToken {
          return false;
        }
        continue;
      }
      return token.kind == K::CloseParenToken
        && self.peek_kind(index) == K::EqualsGreaterThanToken;
    }
  }

  /// Roslyn's `ScanExplicitlyTypedLambda`.
  fn scan_explicitly_typed_lambda(&mut self, precedence: Precedence) -> bool {
    if precedence > Precedence::Expression {
      return false;
    }
    self.lookahead(|p| {
      loop {
        p.skip();
        if p.parse_attribute_declarations(true).is_err() {
          return false;
        }
        if is_parameter_modifier_excluding_scoped(p.kind()) || p.ckind() == K::ScopedKeyword {
          let mark = p.mark();
          if p.parse_parameter_modifiers(false, true).is_err() {
            return false;
          }
          p.scratch.truncate(mark);
        }
        if p.should_parse_lambda_parameter_type() && p.scan_type(false) == ScanTypeFlags::NotType {
          return false;
        }
        if p.is_true_identifier() {
          p.skip();
        }
        if p.kind() == K::EqualsToken {
          p.skip();
          if p.kind() == K::OpenBracketToken {
            return false;
          }
          if p.parse_expression_core().is_err() {
            return false;
          }
        }
        match p.kind() {
          K::CommaToken => {}
          K::CloseParenToken => return p.peek_kind(1) == K::EqualsGreaterThanToken,
          _ => return false,
        }
      }
    })
  }

  /// Roslyn's `ShouldParseLambdaParameterType`.
  fn should_parse_lambda_parameter_type(&mut self) -> bool {
    if is_predefined_type(self.kind())
      || self.kind() == K::OpenParenToken
      || self.is_function_pointer_start()
    {
      return true;
    }
    let current = *self.cur();
    self.is_true_identifier_token(&current)
      && !matches!(
        self.peek_kind(1),
        K::CommaToken
          | K::CloseParenToken
          | K::EqualsGreaterThanToken
          | K::OpenBraceToken
          | K::EqualsToken
      )
  }

  /// Roslyn's `IsAnonymousFunctionAsyncModifier`.
  fn is_anonymous_function_async_modifier(&self) -> bool {
    match self.peek_kind(1) {
      K::OpenParenToken
      | K::IdentifierToken
      | K::StaticKeyword
      | K::RefKeyword
      | K::DelegateKeyword => true,
      kind => is_predefined_type(kind),
    }
  }

  /// Roslyn's `ParseAnonymousFunctionModifiers`: pushes them to the scratch stack, and tells whether one is `async`.
  fn parse_anonymous_function_modifiers(&mut self) -> bool {
    let allow_partial = self.ckind() == K::PartialKeyword && {
      let mut index = 1;
      loop {
        let token = self.peek(index);
        if token.kind == K::StaticKeyword {
          break true;
        }
        if !matches!(token.contextual, K::PartialKeyword | K::AsyncKeyword)
          || token.kind == K::EndOfFileToken
        {
          break false;
        }
        index += 1;
      }
    };
    let mut is_async = false;
    loop {
      if allow_partial && self.ckind() == K::PartialKeyword {
        let token = self.eat_as(K::PartialKeyword);
        self.push(token);
      } else if self.kind() == K::StaticKeyword {
        let token = self.eat();
        self.push(token);
      } else if self.ckind() == K::AsyncKeyword && self.is_anonymous_function_async_modifier() {
        let token = self.eat_as(K::AsyncKeyword);
        self.push(token);
        is_async = true;
      } else {
        return is_async;
      }
    }
  }

  /// Roslyn's `IsUnambiguousAnonymousFunctionModifierListFollowedByOpenParen`.
  pub(super) fn is_unambiguous_anonymous_function_modifier_list_followed_by_open_paren(
    &mut self,
  ) -> bool {
    self.lookahead(|p| {
      let mark = p.mark();
      p.parse_anonymous_function_modifiers();
      let is_static = p.scratch[mark..].iter().any(|it| p.kind_of(*it) == K::StaticKeyword);
      p.scratch.truncate(mark);
      p.kind() == K::OpenParenToken && is_static
    })
  }

  /// Roslyn's `ParseAnonymousMethodExpression`.
  fn parse_anonymous_method_expression(&mut self) -> PResult<Elem> {
    let mark = self.mark();
    let is_async = self.parse_anonymous_function_modifiers();
    let (in_async, force) = (self.in_async, self.force_conditional_access);
    self.in_async |= is_async;
    self.force_conditional_access = false;
    let result = (|| {
      let delegate = self.expect(K::DelegateKeyword)?;
      let parameters = if self.kind() == K::OpenParenToken {
        self.parse_parenthesized_parameter_list(false)?
      } else {
        Elem::ABSENT
      };
      if self.kind() != K::OpenBraceToken {
        self.error("{ expected")?;
      }
      let block = self.parse_block(Elem::ABSENT)?;
      Ok((delegate, parameters, block))
    })();
    self.in_async = in_async;
    self.force_conditional_access = force;
    let (delegate, parameters, block) = result?;
    let modifiers = self.list(mark);
    Ok(
      self.node(
        K::AnonymousMethodExpression,
        &[modifiers, delegate, parameters, block, Elem::ABSENT],
      ),
    )
  }

  /// Roslyn's `TryParseLambdaExpression`: `ABSENT` for `x ? () => y :`.
  fn try_parse_lambda_expression(&mut self) -> PResult<Elem> {
    let point = self.reset_point();
    let lambda = self.parse_lambda_expression()?;
    if self.kind() == K::ColonToken
      && self.kind_of(lambda) == K::ParenthesizedLambdaExpression
      && self.kind_of(self.slot(lambda, 2)) == K::NullableType
    {
      self.restore(point);
      return Ok(Elem::ABSENT);
    }
    self.release(point)?;
    Ok(lambda)
  }

  /// Roslyn's `ParseLambdaExpression`.
  fn parse_lambda_expression(&mut self) -> PResult<Elem> {
    let attributes = self.parse_attribute_declarations(true)?;
    let mark = self.mark();
    let is_async = self.parse_anonymous_function_modifiers();
    let (in_async, force) = (self.in_async, self.force_conditional_access);
    self.in_async |= is_async;
    self.force_conditional_access = false;
    let result = self.parse_lambda_rest();
    self.in_async = in_async;
    self.force_conditional_access = force;
    let (kind, slots) = result?;
    let modifiers = self.list(mark);
    if kind == K::ParenthesizedLambdaExpression {
      let [return_type, parameters, arrow, block, body] = slots;
      return Ok(
        self.node(kind, &[attributes, modifiers, return_type, parameters, arrow, block, body]),
      );
    }
    let [parameter, arrow, block, body, _] = slots;
    Ok(self.node(kind, &[attributes, modifiers, parameter, arrow, block, body]))
  }

  fn parse_lambda_rest(&mut self) -> PResult<(K, [Elem; 5])> {
    let point = self.reset_point();
    let mut return_type = self.parse_return_type()?;
    if self.kind() != K::OpenParenToken {
      self.restore(point);
      return_type = Elem::ABSENT;
    } else {
      self.release(point)?;
    }
    if self.kind() == K::OpenParenToken {
      let parameters = self.parse_lambda_parameter_list()?;
      let arrow = self.expect(K::EqualsGreaterThanToken)?;
      let (block, body) = self.parse_lambda_body()?;
      return Ok((K::ParenthesizedLambdaExpression, [return_type, parameters, arrow, block, body]));
    }
    let identifier =
      if self.kind() != K::IdentifierToken && self.peek_kind(1) == K::EqualsGreaterThanToken {
        self.error("Identifier expected")?;
        self.eat_as(K::IdentifierToken)
      } else {
        self.parse_identifier_token()?
      };
    let arrow = self.expect(K::EqualsGreaterThanToken)?;
    let parameter = self
      .node(K::Parameter, &[Elem::ABSENT, Elem::ABSENT, Elem::ABSENT, identifier, Elem::ABSENT]);
    let (block, body) = self.parse_lambda_body()?;
    Ok((K::SimpleLambdaExpression, [parameter, arrow, block, body, Elem::ABSENT]))
  }

  /// Roslyn's `ParseLambdaBody`.
  fn parse_lambda_body(&mut self) -> PResult<(Elem, Elem)> {
    if self.kind() == K::OpenBraceToken {
      return Ok((self.parse_block(Elem::ABSENT)?, Elem::ABSENT));
    }
    Ok((Elem::ABSENT, self.parse_possible_ref_expression()?))
  }

  /// Roslyn's `ParseLambdaParameterList`.
  fn parse_lambda_parameter_list(&mut self) -> PResult<Elem> {
    let open = self.expect(K::OpenParenToken)?;
    let save = self.term;
    self.term |= term::IS_END_OF_PARAMETER_LIST;
    let parameters = self.parse_comma_list(
      K::CloseParenToken,
      false,
      false,
      |p| p.is_possible_lambda_parameter(),
      |p| p.parse_lambda_parameter(),
    );
    self.term = save;
    let parameters = parameters?;
    let close = self.expect(K::CloseParenToken)?;
    Ok(self.node(K::ParameterList, &[open, parameters, close]))
  }

  /// Roslyn's `IsPossibleLambdaParameter`.
  fn is_possible_lambda_parameter(&mut self) -> bool {
    match self.kind() {
      K::ParamsKeyword
      | K::ReadOnlyKeyword
      | K::RefKeyword
      | K::OutKeyword
      | K::InKeyword
      | K::OpenParenToken
      | K::OpenBracketToken => true,
      K::IdentifierToken => self.is_true_identifier(),
      K::DelegateKeyword => self.is_function_pointer_start(),
      kind => is_predefined_type(kind),
    }
  }

  /// Roslyn's `ParseLambdaParameter`.
  fn parse_lambda_parameter(&mut self) -> PResult<Elem> {
    let attributes = self.parse_attribute_declarations(false)?;
    let mark = self.mark();
    if is_parameter_modifier_excluding_scoped(self.kind()) || self.ckind() == K::ScopedKeyword {
      self.parse_parameter_modifiers(false, true)?;
    }
    let ty = if self.should_parse_lambda_parameter_type() {
      self.parse_type_mode(ParseTypeMode::Parameter, 0)?
    } else {
      Elem::ABSENT
    };
    let identifier = self.parse_identifier_token()?;
    let default = if self.kind() == K::EqualsToken {
      let equals = self.eat();
      let value = self.parse_expression_core()?;
      self.node(K::EqualsValueClause, &[equals, value])
    } else {
      Elem::ABSENT
    };
    let modifiers = self.list(mark);
    Ok(self.node(K::Parameter, &[attributes, modifiers, ty, identifier, default]))
  }

  // ───────────────────────────── creation ─────────────────────────────

  /// Roslyn's `ParseNewExpression`.
  fn parse_new_expression(&mut self) -> PResult<Elem> {
    match self.peek_kind(1) {
      K::OpenBraceToken => self.parse_anonymous_type_expression(),
      K::OpenBracketToken => self.parse_implicitly_typed_array_creation(),
      _ => self.parse_array_or_object_creation_expression(),
    }
  }

  /// Roslyn's `ParseAnonymousTypeExpression`.
  fn parse_anonymous_type_expression(&mut self) -> PResult<Elem> {
    let new = self.eat();
    let open = self.eat();
    let members = self.parse_comma_list(
      K::CloseBraceToken,
      true,
      false,
      |p| p.is_possible_expression(),
      |p| {
        let name = if p.is_named_assignment() { p.parse_name_equals()? } else { Elem::ABSENT };
        let expression = p.parse_expression_core()?;
        Ok(p.node(K::AnonymousObjectMemberDeclarator, &[name, expression]))
      },
    )?;
    let close = self.expect(K::CloseBraceToken)?;
    Ok(self.node(K::AnonymousObjectCreationExpression, &[new, open, members, close]))
  }

  /// Roslyn's `ParseImplicitlyTypedArrayCreation`.
  fn parse_implicitly_typed_array_creation(&mut self) -> PResult<Elem> {
    let new = self.eat();
    let open = self.eat();
    let mark = self.mark();
    loop {
      if self.is_possible_expression() {
        self.error("Invalid array")?;
        self.parse_expression_core()?;
      }
      if self.kind() != K::CommaToken {
        break;
      }
      let comma = self.eat();
      self.push(comma);
    }
    let commas = self.list(mark);
    let close = self.expect(K::CloseBracketToken)?;
    let initializer = self.parse_array_initializer()?;
    Ok(self.node(K::ImplicitArrayCreationExpression, &[new, open, commas, close, initializer]))
  }

  /// Roslyn's `ParseArrayOrObjectCreationExpression`.
  fn parse_array_or_object_creation_expression(&mut self) -> PResult<Elem> {
    let new = self.eat();
    let mut ty = Elem::ABSENT;
    if !self.is_implicit_object_creation() {
      ty = self.parse_type_mode(ParseTypeMode::NewExpression, 0)?;
      if self.kind_of(ty) == K::ArrayType {
        let initializer = if self.kind() == K::OpenBraceToken {
          self.parse_array_initializer()?
        } else {
          Elem::ABSENT
        };
        return Ok(self.node(K::ArrayCreationExpression, &[new, ty, initializer]));
      }
    }
    let arguments = if self.kind() == K::OpenParenToken {
      self.parse_parenthesized_argument_list()?
    } else {
      Elem::ABSENT
    };
    let initializer = if self.kind() == K::OpenBraceToken {
      self.parse_object_or_collection_initializer()?
    } else {
      Elem::ABSENT
    };
    if arguments.is_absent() && initializer.is_absent() {
      self.error("A new expression requires an argument list or (), [], or {} after type")?;
    }
    if ty.is_absent() {
      return Ok(self.node(K::ImplicitObjectCreationExpression, &[new, arguments, initializer]));
    }
    Ok(self.node(K::ObjectCreationExpression, &[new, ty, arguments, initializer]))
  }

  /// Roslyn's `IsImplicitObjectCreation`.
  fn is_implicit_object_creation(&mut self) -> bool {
    if self.kind() != K::OpenParenToken {
      return false;
    }
    self.lookahead(|p| {
      p.skip();
      if p.scan_tuple_type() != ScanTypeFlags::NotType
        && matches!(p.kind(), K::QuestionToken | K::OpenBracketToken | K::OpenParenToken)
      {
        return false;
      }
      true
    })
  }

  /// Roslyn's `ParseWithExpression`.
  fn parse_with_expression(&mut self, receiver: Elem, with: Elem) -> PResult<Elem> {
    let open = self.expect(K::OpenBraceToken)?;
    let list = self.parse_comma_list(
      K::CloseBraceToken,
      true,
      false,
      |p| p.is_possible_expression(),
      |p| p.parse_expression_core(),
    )?;
    let close = self.expect(K::CloseBraceToken)?;
    let initializer = self.node(K::WithInitializerExpression, &[open, list, close]);
    Ok(self.node(K::WithExpression, &[receiver, with, initializer]))
  }

  /// Roslyn's `ParseObjectOrCollectionInitializer`.
  fn parse_object_or_collection_initializer(&mut self) -> PResult<Elem> {
    let open = self.eat();
    let list = self.parse_comma_list(
      K::CloseBraceToken,
      true,
      false,
      |p| p.is_initializer_member(),
      |p| p.parse_object_or_collection_initializer_member(),
    )?;
    let count = self.slot_count(list);
    let object = count == 0
      || (0..count).step_by(2).any(|index| {
        let item = self.slot(list, index);
        self.kind_of(item) == K::SimpleAssignmentExpression
          && matches!(
            self.kind_of(self.slot(item, 0)),
            K::IdentifierName | K::ImplicitElementAccess
          )
      });
    let kind =
      if object { K::ObjectInitializerExpression } else { K::CollectionInitializerExpression };
    let close = self.expect(K::CloseBraceToken)?;
    Ok(self.node(kind, &[open, list, close]))
  }

  /// Roslyn's `IsInitializerMember`.
  fn is_initializer_member(&mut self) -> bool {
    matches!(self.kind(), K::OpenBraceToken | K::OpenBracketToken)
      || self.is_named_assignment()
      || self.is_possible_expression()
  }

  /// Roslyn's `ParseObjectOrCollectionInitializerMember`.
  fn parse_object_or_collection_initializer_member(&mut self) -> PResult<Elem> {
    match self.kind() {
      K::OpenBraceToken => {
        let open = self.eat();
        let list = self.parse_comma_list(
          K::CloseBraceToken,
          false,
          false,
          |p| p.is_possible_expression(),
          |p| p.parse_expression_core(),
        )?;
        let close = self.expect(K::CloseBraceToken)?;
        Ok(self.node(K::ComplexElementInitializerExpression, &[open, list, close]))
      }
      K::OpenBracketToken => {
        let arguments = self.parse_bracketed_argument_list()?;
        let left = self.node(K::ImplicitElementAccess, &[arguments]);
        let equals = self.expect(K::EqualsToken)?;
        let right = self.parse_initializer_value()?;
        Ok(self.node(K::SimpleAssignmentExpression, &[left, equals, right]))
      }
      _ if self.is_true_identifier()
        && matches!(self.peek_kind(1), K::EqualsToken | K::ColonToken) =>
      {
        let left = self.parse_identifier_name()?;
        let equals = if self.kind() == K::ColonToken {
          self.error("= expected")?;
          self.eat_as(K::EqualsToken)
        } else {
          self.expect(K::EqualsToken)?
        };
        let right = self.parse_initializer_value()?;
        Ok(self.node(K::SimpleAssignmentExpression, &[left, equals, right]))
      }
      _ => self.parse_possible_ref_expression(),
    }
  }

  fn parse_initializer_value(&mut self) -> PResult<Elem> {
    if self.kind() == K::OpenBraceToken {
      return self.parse_object_or_collection_initializer();
    }
    self.parse_possible_ref_expression()
  }

  /// Roslyn's `ParseArrayInitializer`.
  pub(super) fn parse_array_initializer(&mut self) -> PResult<Elem> {
    let open = self.expect(K::OpenBraceToken)?;
    let list = self.parse_comma_list(
      K::CloseBraceToken,
      true,
      false,
      |p| p.kind() == K::OpenBraceToken || p.is_possible_expression(),
      |p| p.parse_variable_initializer(),
    )?;
    let close = self.expect(K::CloseBraceToken)?;
    Ok(self.node(K::ArrayInitializerExpression, &[open, list, close]))
  }

  /// Roslyn's `ParseStackAllocExpression`.
  fn parse_stackalloc_expression(&mut self) -> PResult<Elem> {
    let keyword = self.eat();
    if self.kind() == K::OpenBracketToken {
      let open = self.eat();
      loop {
        if self.is_possible_expression() {
          self.error("Invalid stackalloc array")?;
          self.parse_expression_core()?;
        }
        if self.kind() != K::CommaToken {
          break;
        }
        self.error("Invalid stackalloc array")?;
        self.eat();
      }
      let close = self.expect(K::CloseBracketToken)?;
      let initializer = self.parse_array_initializer()?;
      return Ok(
        self
          .node(K::ImplicitStackAllocArrayCreationExpression, &[keyword, open, close, initializer]),
      );
    }
    let ty = self.parse_type(0)?;
    let initializer =
      if self.kind() == K::OpenBraceToken { self.parse_array_initializer()? } else { Elem::ABSENT };
    Ok(self.node(K::StackAllocArrayCreationExpression, &[keyword, ty, initializer]))
  }

  /// Roslyn's `ParseCollectionExpression`.
  pub(super) fn parse_collection_expression(&mut self) -> PResult<Elem> {
    let open = self.expect(K::OpenBracketToken)?;
    let list = self.parse_comma_list(
      K::CloseBracketToken,
      true,
      false,
      |p| p.is_possible_expression(),
      |p| p.parse_collection_element(),
    )?;
    let close = self.expect(K::CloseBracketToken)?;
    Ok(self.node(K::CollectionExpression, &[open, list, close]))
  }

  /// Roslyn's `ParseCollectionElement`.
  fn parse_collection_element(&mut self) -> PResult<Elem> {
    if self.ckind() == K::WithKeyword && self.peek_kind(1) == K::OpenParenToken {
      let with = self.eat_as(K::WithKeyword);
      let arguments = self.parse_parenthesized_argument_list()?;
      return Ok(self.node(K::WithElement, &[with, arguments]));
    }
    if self.is_at_dot_dot() {
      let operator = self.eat_dot_dot()?;
      let expression = self.parse_expression_core()?;
      return Ok(self.node(K::SpreadElement, &[operator, expression]));
    }
    let expression = self.parse_expression_core()?;
    Ok(self.node(K::ExpressionElement, &[expression]))
  }

  // ───────────────────────────── queries ─────────────────────────────

  /// Roslyn's `IsQueryExpression`.
  pub(super) fn is_query_expression(&mut self, may_be_variable: bool, may_be_member: bool) -> bool {
    self.ckind() == K::FromKeyword
      && self.is_query_expression_after_from(may_be_variable, may_be_member)
  }

  /// Roslyn's `IsQueryExpressionAfterFrom`.
  fn is_query_expression_after_from(&mut self, may_be_variable: bool, may_be_member: bool) -> bool {
    let next = self.peek_kind(1);
    if is_predefined_type(next) {
      return true;
    }
    if next == K::IdentifierToken {
      let after = self.peek_kind(2);
      if after == K::InKeyword {
        return true;
      }
      if may_be_variable && matches!(after, K::SemicolonToken | K::CommaToken | K::EqualsToken) {
        return false;
      }
      if may_be_member {
        if matches!(after, K::OpenParenToken | K::OpenBraceToken) {
          return false;
        }
      } else {
        return true;
      }
    }
    self.lookahead(|p| {
      p.skip();
      p.scan_type(false) != ScanTypeFlags::NotType
        && matches!(p.kind(), K::IdentifierToken | K::InKeyword)
    })
  }

  /// Roslyn's `ParseQueryExpression`.
  pub(super) fn parse_query_expression(&mut self, _precedence: Precedence) -> PResult<Elem> {
    let in_query = self.in_query;
    self.in_query = true;
    let result = (|| {
      let from = self.parse_from_clause()?;
      let body = self.parse_query_body()?;
      Ok(self.node(K::QueryExpression, &[from, body]))
    })();
    self.in_query = in_query;
    result
  }

  /// Roslyn's `ParseQueryBody`.
  fn parse_query_body(&mut self) -> PResult<Elem> {
    self.enter()?;
    let result = self.parse_query_body_core();
    self.leave();
    result
  }

  fn parse_query_body_core(&mut self) -> PResult<Elem> {
    let mark = self.mark();
    loop {
      let clause = match self.ckind() {
        K::FromKeyword => self.parse_from_clause()?,
        K::JoinKeyword => self.parse_join_clause()?,
        K::LetKeyword => {
          let keyword = self.eat_as(K::LetKeyword);
          let identifier = self.parse_identifier_token()?;
          let equals = self.expect(K::EqualsToken)?;
          let expression = self.parse_expression_core()?;
          self.node(K::LetClause, &[keyword, identifier, equals, expression])
        }
        K::WhereKeyword => {
          let keyword = self.eat_as(K::WhereKeyword);
          let condition = self.parse_expression_core()?;
          self.node(K::WhereClause, &[keyword, condition])
        }
        K::OrderByKeyword => self.parse_order_by_clause()?,
        _ => break,
      };
      self.push(clause);
    }
    let clauses = self.list(mark);
    let select_or_group = match self.ckind() {
      K::SelectKeyword => {
        let keyword = self.eat_as(K::SelectKeyword);
        let expression = self.parse_expression_core()?;
        self.node(K::SelectClause, &[keyword, expression])
      }
      K::GroupKeyword => {
        let keyword = self.eat_as(K::GroupKeyword);
        let group = self.parse_expression_core()?;
        let by = self.expect_contextual(K::ByKeyword)?;
        let key = self.parse_expression_core()?;
        self.node(K::GroupClause, &[keyword, group, by, key])
      }
      _ => {
        self.error("A query body must end with a select clause or a group clause")?;
        let keyword = self.missing(K::SelectKeyword)?;
        let expression = self.missing_identifier_name()?;
        self.node(K::SelectClause, &[keyword, expression])
      }
    };
    let continuation = if self.ckind() == K::IntoKeyword {
      let into = self.eat_as(K::IntoKeyword);
      let identifier = self.parse_identifier_token()?;
      let body = self.parse_query_body()?;
      self.node(K::QueryContinuation, &[into, identifier, body])
    } else {
      Elem::ABSENT
    };
    Ok(self.node(K::QueryBody, &[clauses, select_or_group, continuation]))
  }

  /// Roslyn's `ParseFromClause`.
  fn parse_from_clause(&mut self) -> PResult<Elem> {
    let from = self.eat_as(K::FromKeyword);
    let ty = if self.peek_kind(1) != K::InKeyword { self.parse_type(0)? } else { Elem::ABSENT };
    let name = if self.peek_ckind(1) == K::InKeyword
      && (self.kind() != K::IdentifierToken
        || super::member_parts::is_query_contextual_keyword(self.ckind()))
    {
      self.error("Identifier expected")?;
      self.eat_as(K::IdentifierToken)
    } else {
      self.parse_identifier_token()?
    };
    let in_keyword = self.expect(K::InKeyword)?;
    let expression = self.parse_expression_core()?;
    Ok(self.node(K::FromClause, &[from, ty, name, in_keyword, expression]))
  }

  /// Roslyn's `ParseJoinClause`.
  fn parse_join_clause(&mut self) -> PResult<Elem> {
    let join = self.eat_as(K::JoinKeyword);
    let ty = if self.peek_kind(1) != K::InKeyword { self.parse_type(0)? } else { Elem::ABSENT };
    let identifier = self.parse_identifier_token()?;
    let in_keyword = self.expect(K::InKeyword)?;
    let in_expression = self.parse_expression_core()?;
    let on = self.expect_contextual(K::OnKeyword)?;
    let left = self.parse_expression_core()?;
    let equals = self.expect_contextual(K::EqualsKeyword)?;
    let right = self.parse_expression_core()?;
    let into = if self.ckind() == K::IntoKeyword {
      let into = self.eat_as(K::IntoKeyword);
      let identifier = self.parse_identifier_token()?;
      self.node(K::JoinIntoClause, &[into, identifier])
    } else {
      Elem::ABSENT
    };
    Ok(self.node(
      K::JoinClause,
      &[join, ty, identifier, in_keyword, in_expression, on, left, equals, right, into],
    ))
  }

  /// Roslyn's `ParseOrderByClause`.
  fn parse_order_by_clause(&mut self) -> PResult<Elem> {
    let keyword = self.eat_as(K::OrderByKeyword);
    let mark = self.mark();
    let ordering = self.parse_ordering()?;
    self.push(ordering);
    while self.kind() == K::CommaToken {
      let comma = self.eat();
      self.push(comma);
      let ordering = self.parse_ordering()?;
      self.push(ordering);
    }
    let orderings = self.list(mark);
    Ok(self.node(K::OrderByClause, &[keyword, orderings]))
  }

  /// Roslyn's `ParseOrdering`.
  fn parse_ordering(&mut self) -> PResult<Elem> {
    let expression = self.parse_expression_core()?;
    let mut kind = K::AscendingOrdering;
    let direction = if is_ordering_direction(self.ckind()) {
      if self.ckind() == K::DescendingKeyword {
        kind = K::DescendingOrdering;
      }
      self.eat_keyword()
    } else {
      Elem::ABSENT
    };
    Ok(self.node(kind, &[expression, direction]))
  }

  // ───────────────────────────── strings ─────────────────────────────

  /// Roslyn's `ParseInterpolatedStringToken`: the parts the lexer read, from the start of the string to its end.
  fn parse_interpolated_string(&mut self) -> PResult<Elem> {
    let token = *self.cur();
    let after = self.pos() + 1;
    let mut at = token.parts as usize;
    let start = self.tokens[at];
    let start = self.add_token(start, start.kind);
    at += 1;
    let mark = self.mark();
    loop {
      let part = self.tokens[at];
      match part.kind {
        K::InterpolatedStringTextToken => {
          let text = self.add_token(part, part.kind);
          let text = self.node(K::InterpolatedStringText, &[text]);
          self.push(text);
          at += 1;
        }
        K::OpenBraceToken => {
          self.seek(at);
          let interpolation = self.parse_interpolation()?;
          self.push(interpolation);
          at = self.pos();
        }
        _ => break,
      }
    }
    let contents = self.list(mark);
    let end = self.tokens[at];
    let end = self.add_token(end, end.kind);
    self.seek(after);
    Ok(self.node(K::InterpolatedStringExpression, &[start, contents, end]))
  }

  /// Roslyn's `ParseInterpolation`, at the `{`, as a parser of its own does it: leaves `pos` after the `}`.
  fn parse_interpolation(&mut self) -> PResult<Elem> {
    let saved = (self.term, self.in_query, self.force_conditional_access);
    self.term = 0;
    self.in_query = false;
    self.force_conditional_access = false;
    let result = (|| {
      let open = self.eat();
      let expression = self.parse_expression_core()?;
      let alignment = if self.kind() == K::CommaToken {
        let comma = self.eat();
        let value = self.parse_expression_core()?;
        self.node(K::InterpolationAlignmentClause, &[comma, value])
      } else {
        Elem::ABSENT
      };
      if self.kind() != K::EndOfFileToken {
        self.error("Unexpected token")?;
        while self.kind() != K::EndOfFileToken {
          self.seek(self.pos() + 1);
        }
      }
      Ok((open, expression, alignment))
    })();
    (self.term, self.in_query, self.force_conditional_access) = saved;
    let (open, expression, alignment) = result?;
    let end = self.tokens[self.pos()];
    self.seek(self.pos() + 1);
    let mut next = self.tokens[self.pos()];
    let format = if next.kind == K::ColonToken {
      next.leading = end.leading;
      next.trailing = end.trailing;
      next.end = end.trailing;
      next.flags = end.flags & crate::csharp::syntax::token_flags::LEADING_NON_WS;
      let colon = self.add_token(next, K::ColonToken);
      self.seek(self.pos() + 1);
      let text = self.tokens[self.pos()];
      let text = self.add_token(text, text.kind);
      self.seek(self.pos() + 1);
      next = self.tokens[self.pos()];
      self.node(K::InterpolationFormatClause, &[colon, text])
    } else {
      next.leading = end.leading;
      next.trailing = end.trailing;
      next.end = end.trailing;
      next.flags = end.flags & crate::csharp::syntax::token_flags::LEADING_NON_WS;
      Elem::ABSENT
    };
    let close = self.add_token(next, K::CloseBraceToken);
    self.seek(self.pos() + 1);
    Ok(self.node(K::Interpolation, &[open, expression, alignment, format, close]))
  }

  // ───────────────────────────── terminators ─────────────────────────────

  /// Roslyn's `IsTerminator`.
  pub(super) fn is_terminator(&mut self) -> bool {
    if self.kind() == K::EndOfFileToken {
      return true;
    }
    let state = self.term;
    let mut bit = 1;
    while bit <= term::IS_PATTERN_IN_SWITCH_EXPRESSION_ARM {
      if state & bit != 0 {
        let stop = match bit {
          term::IS_NAMESPACE_MEMBER_START_OR_STOP => self.is_namespace_member_start_or_stop(),
          term::IS_ATTRIBUTE_DECLARATION_TERMINATOR => self.is_attribute_declaration_terminator(),
          term::IS_POSSIBLE_AGGREGATE_CLAUSE_START_OR_STOP => {
            self.is_possible_aggregate_clause_start_or_stop()
          }
          term::IS_POSSIBLE_MEMBER_START_OR_STOP => {
            super::decls::can_start_member(self.kind()) || self.kind() == K::CloseBraceToken
          }
          term::IS_END_OF_RETURN_TYPE => self.is_end_of_return_type(),
          term::IS_END_OF_PARAMETER_LIST => self.is_end_of_parameter_list(),
          term::IS_END_OF_FIELD_DECLARATION => self.kind() == K::SemicolonToken,
          term::IS_POSSIBLE_END_OF_VARIABLE_DECLARATION => {
            self.is_possible_end_of_variable_declaration()
          }
          term::IS_END_OF_TYPE_ARGUMENT_LIST => self.is_end_of_type_argument_list(),
          term::IS_POSSIBLE_STATEMENT_START_OR_STOP => self.is_possible_statement_start_or_stop(),
          term::IS_END_OF_FIXED_STATEMENT => self.is_end_of_fixed_statement(),
          term::IS_END_OF_TRY_BLOCK => self.is_end_of_try_block(),
          term::IS_END_OF_CATCH_CLAUSE | term::IS_END_OF_FILTER_CLAUSE => {
            self.is_end_of_catch_clause()
          }
          term::IS_END_OF_CATCH_BLOCK => self.is_end_of_catch_block(),
          term::IS_END_OF_DO_WHILE_EXPRESSION => self.is_end_of_do_while_expression(),
          term::IS_END_OF_FOR_STATEMENT_ARGUMENT => self.is_end_of_for_statement_argument(),
          term::IS_END_OF_DECLARATION_CLAUSE => self.is_end_of_declaration_clause(),
          term::IS_END_OF_ARGUMENT_LIST => {
            matches!(self.kind(), K::CloseParenToken | K::CloseBracketToken)
          }
          term::IS_SWITCH_SECTION_START => self.is_possible_switch_section(),
          term::IS_END_OF_TYPE_PARAMETER_LIST => self.is_end_of_type_parameter_list(),
          term::IS_END_OF_METHOD_SIGNATURE => {
            matches!(self.kind(), K::SemicolonToken | K::OpenBraceToken)
          }
          term::IS_END_OF_NAME_IN_EXPLICIT_INTERFACE => self.is_end_of_name_in_explicit_interface(),
          term::IS_END_OF_FUNCTION_POINTER_PARAMETER_LIST => self.kind() == K::GreaterThanToken,
          term::IS_END_OF_FUNCTION_POINTER_PARAMETER_LIST_ERRORED => {
            matches!(self.kind(), K::GreaterThanToken | K::CloseParenToken)
          }
          term::IS_END_OF_FUNCTION_POINTER_CALLING_CONVENTION => {
            self.kind() == K::CloseBracketToken
          }
          term::IS_END_OF_TYPE_SIGNATURE => {
            matches!(self.kind(), K::SemicolonToken | K::OpenBraceToken)
          }
          _ => false,
        };
        if stop {
          return true;
        }
      }
      bit <<= 1;
    }
    false
  }
}
