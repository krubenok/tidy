//! Patterns: Roslyn's `LanguageParser_Patterns`, with its conversions between patterns, types and expressions.

use super::expressions::{Precedence, binary_expression, precedence_of};
use super::facts::contextual_keyword_kind;
use super::member_parts::is_binary_operator_token;
use super::members::is_predefined_type;
use super::parser::{K, PResult, Parser, term};
use super::types::{ParseTypeMode, ScanTypeFlags};
use crate::csharp::syntax::Elem;

/// Whether a node is a pattern: Roslyn's `PatternSyntax`.
pub(super) fn is_pattern_kind(kind: K) -> bool {
  matches!(
    kind,
    K::DiscardPattern
      | K::DeclarationPattern
      | K::VarPattern
      | K::RecursivePattern
      | K::ConstantPattern
      | K::ParenthesizedPattern
      | K::RelationalPattern
      | K::TypePattern
      | K::OrPattern
      | K::AndPattern
      | K::NotPattern
      | K::ListPattern
      | K::SlicePattern
  )
}

impl Parser<'_> {
  /// Roslyn's `ParseTypeOrPatternForIsOperator`.
  pub(super) fn parse_type_or_pattern_for_is_operator(&mut self) -> PResult<Elem> {
    let pattern = self.parse_pattern(precedence_of(K::IsPatternExpression), true, false)?;
    match self.kind_of(pattern) {
      K::ConstantPattern => {
        let expression = self.slot(pattern, 0);
        if self.is_convertible_to_type(expression) {
          self.convert_expression_to_type(expression);
          return Ok(expression);
        }
        Ok(pattern)
      }
      K::TypePattern => Ok(self.slot(pattern, 0)),
      K::DiscardPattern => Ok(self.discard_to_identifier_name(pattern)),
      _ => Ok(pattern),
    }
  }

  /// The `_` of a discard pattern, as an identifier name: Roslyn's `ConvertToIdentifier`.
  fn discard_to_identifier_name(&mut self, pattern: Elem) -> Elem {
    let underscore = self.slot(pattern, 0);
    self.retype_token(underscore, K::IdentifierToken);
    self.node(K::IdentifierName, &[underscore])
  }

  /// Whether Roslyn's `ConvertExpressionToType` succeeds.
  fn is_convertible_to_type(&self, expression: Elem) -> bool {
    match self.kind_of(expression) {
      K::IdentifierName | K::GenericName | K::AliasQualifiedName => true,
      K::SimpleMemberAccessExpression => self.is_convertible_to_type(self.slot(expression, 0)),
      _ => false,
    }
  }

  /// Roslyn's `ConvertExpressionToType`, once it is known to succeed: member accesses become qualified names.
  fn convert_expression_to_type(&mut self, expression: Elem) {
    if self.kind_of(expression) == K::SimpleMemberAccessExpression {
      self.convert_expression_to_type(self.slot(expression, 0));
      self.set_kind(expression, K::QualifiedName);
    }
  }

  /// Roslyn's `ConvertTypeToExpression`: qualified names become member accesses.
  fn convert_type_to_expression(&mut self, ty: Elem, permit_type_arguments: bool) -> bool {
    match self.kind_of(ty) {
      K::GenericName => permit_type_arguments,
      K::IdentifierName => true,
      K::QualifiedName => {
        if !permit_type_arguments && self.kind_of(self.slot(ty, 2)) == K::GenericName {
          return false;
        }
        self.convert_type_to_expression(self.slot(ty, 0), true);
        self.set_kind(ty, K::SimpleMemberAccessExpression);
        true
      }
      _ => false,
    }
  }

  /// Roslyn's `ConvertPatternToExpressionIfPossible`.
  fn convert_pattern_to_expression_if_possible(
    &mut self,
    pattern: Elem,
    permit_type_arguments: bool,
  ) -> Elem {
    match self.kind_of(pattern) {
      K::ConstantPattern => self.slot(pattern, 0),
      K::TypePattern => {
        let ty = self.slot(pattern, 0);
        if self.convert_type_to_expression(ty, permit_type_arguments) { ty } else { pattern }
      }
      K::DiscardPattern => self.discard_to_identifier_name(pattern),
      _ => pattern,
    }
  }

  /// Roslyn's `ParsePattern`.
  pub(super) fn parse_pattern(
    &mut self,
    precedence: Precedence,
    after_is: bool,
    in_switch_arm: bool,
  ) -> PResult<Elem> {
    self.enter()?;
    let result = self.parse_disjunctive_pattern(precedence, after_is, in_switch_arm);
    self.leave();
    result
  }

  fn parse_disjunctive_pattern(
    &mut self,
    precedence: Precedence,
    after_is: bool,
    in_switch_arm: bool,
  ) -> PResult<Elem> {
    let mut result = self.parse_conjunctive_pattern(precedence, after_is, in_switch_arm)?;
    while self.ckind() == K::OrKeyword {
      let operator = self.eat_as(K::OrKeyword);
      let right = self.parse_conjunctive_pattern(precedence, after_is, in_switch_arm)?;
      result = self.node(K::OrPattern, &[result, operator, right]);
    }
    Ok(result)
  }

  fn parse_conjunctive_pattern(
    &mut self,
    precedence: Precedence,
    after_is: bool,
    in_switch_arm: bool,
  ) -> PResult<Elem> {
    let mut result = self.parse_negated_pattern(precedence, after_is, in_switch_arm)?;
    while self.ckind() == K::AndKeyword {
      let operator = self.eat_as(K::AndKeyword);
      let right = self.parse_negated_pattern(precedence, after_is, in_switch_arm)?;
      result = self.node(K::AndPattern, &[result, operator, right]);
    }
    Ok(result)
  }

  fn parse_negated_pattern(
    &mut self,
    precedence: Precedence,
    after_is: bool,
    in_switch_arm: bool,
  ) -> PResult<Elem> {
    match self.kind() {
      K::IdentifierToken if self.ckind() == K::NotKeyword => {
        self.enter()?;
        let operator = self.eat_as(K::NotKeyword);
        let pattern = self.parse_negated_pattern(precedence, after_is, in_switch_arm);
        self.leave();
        let pattern = pattern?;
        Ok(self.node(K::NotPattern, &[operator, pattern]))
      }
      K::EqualsEqualsToken | K::ExclamationEqualsToken => {
        self.error("The equality operator is not supported in patterns")?;
        self.eat();
        self.parse_negated_pattern(precedence, after_is, in_switch_arm)
      }
      _ => self.parse_primary_pattern(precedence, after_is, in_switch_arm),
    }
  }

  /// Roslyn's `LooksLikeTypeOfPattern`.
  fn looks_like_type_of_pattern(&mut self) -> bool {
    let kind = self.kind();
    if is_predefined_type(kind) {
      return true;
    }
    if kind == K::IdentifierToken
      && self.ckind() != K::UnderscoreToken
      && (self.ckind() != K::NameOfKeyword || self.peek_kind(1) != K::OpenParenToken)
    {
      return true;
    }
    if kind == K::OpenParenToken && self.lookahead(|p| p.scan_type(true) != ScanTypeFlags::NotType)
    {
      return true;
    }
    self.is_function_pointer_start()
  }

  fn parse_primary_pattern(
    &mut self,
    precedence: Precedence,
    after_is: bool,
    in_switch_arm: bool,
  ) -> PResult<Elem> {
    match self.kind() {
      K::CommaToken
      | K::SemicolonToken
      | K::CloseBraceToken
      | K::CloseParenToken
      | K::CloseBracketToken
      | K::EqualsGreaterThanToken => {
        self.error("Pattern missing")?;
        let name = self.missing_identifier_name()?;
        return Ok(self.node(K::ConstantPattern, &[name]));
      }
      _ => {}
    }
    if self.ckind() == K::UnderscoreToken {
      let underscore = self.eat_as(K::UnderscoreToken);
      return Ok(self.node(K::DiscardPattern, &[underscore]));
    }
    match self.kind() {
      K::OpenBracketToken => return self.parse_list_pattern(in_switch_arm),
      K::DotToken if self.is_at_dot_dot() => {
        let operator = self.eat_dot_dot()?;
        let pattern = if self.is_possible_subpattern_element() {
          self.parse_pattern(precedence, false, in_switch_arm)?
        } else {
          Elem::ABSENT
        };
        return Ok(self.node(K::SlicePattern, &[operator, pattern]));
      }
      K::LessThanToken
      | K::LessThanEqualsToken
      | K::GreaterThanToken
      | K::GreaterThanEqualsToken
      | K::EqualsEqualsToken
      | K::ExclamationEqualsToken => {
        let operator = self.eat();
        let expression = self.parse_sub_expression(Precedence::Relational)?;
        return Ok(self.node(K::RelationalPattern, &[operator, expression]));
      }
      _ => {}
    }
    let point = self.reset_point();
    let mut ty = Elem::ABSENT;
    if self.looks_like_type_of_pattern() {
      ty = self.parse_type_mode(
        if after_is { ParseTypeMode::AfterIs } else { ParseTypeMode::DefinitePattern },
        0,
      )?;
      if self.is_missing_node(ty) || !self.can_token_follow_type_in_pattern(precedence) {
        self.reset(&point);
        ty = Elem::ABSENT;
      }
    }
    if let Some(pattern) = self.parse_pattern_continued(ty, precedence, in_switch_arm)? {
      self.release(point)?;
      return Ok(pattern);
    }
    self.reset(&point);
    let value = self.parse_sub_expression(precedence)?;
    self.release(point)?;
    Ok(self.node(K::ConstantPattern, &[value]))
  }

  /// Whether all of a node's tokens are missing: Roslyn's `IsMissing`.
  fn is_missing_node(&self, elem: Elem) -> bool {
    let Some(node) = elem.as_node() else { return self.is_missing_token(elem) };
    let data = &self.tree.nodes[node as usize];
    (data.first_token..data.end_token).all(|token| self.tree.tokens[token as usize].len == 0)
  }

  /// Roslyn's `CanTokenFollowTypeInPattern`.
  fn can_token_follow_type_in_pattern(&self, precedence: Precedence) -> bool {
    match self.kind() {
      K::OpenParenToken
      | K::OpenBraceToken
      | K::IdentifierToken
      | K::CloseBraceToken
      | K::CloseBracketToken
      | K::CloseParenToken
      | K::CommaToken
      | K::SemicolonToken => true,
      K::DotToken | K::MinusGreaterThanToken | K::ExclamationToken => false,
      kind => {
        !is_binary_operator_token(kind) || precedence_of(binary_expression(kind)) <= precedence
      }
    }
  }

  /// The contextual kind of a token in the tree, by its text.
  fn token_contextual(&self, elem: Elem) -> K {
    let Some(token) = elem.as_token() else { return K::None };
    let text = self.token_text(token);
    if text.starts_with('@') || text.contains('\\') {
      return K::IdentifierToken;
    }
    contextual_keyword_kind(text.as_bytes())
  }

  /// Roslyn's `ParsePatternContinued`: `None` for the caller to parse an expression.
  fn parse_pattern_continued(
    &mut self,
    ty: Elem,
    precedence: Precedence,
    in_switch_arm: bool,
  ) -> PResult<Option<Elem>> {
    if self.kind_of(ty) == K::IdentifierName {
      let identifier = self.slot(ty, 0);
      if self.token_contextual(identifier) == K::VarKeyword
        && (self.kind() == K::OpenParenToken || self.is_valid_pattern_designation(in_switch_arm))
      {
        self.retype_token(identifier, K::VarKeyword);
        let designation = self.parse_designation(true)?;
        return Ok(Some(self.node(K::VarPattern, &[identifier, designation])));
      }
    }
    if self.kind() == K::OpenParenToken
      && (!ty.is_absent() || !self.lookahead(|p| p.scan_cast(true, in_switch_arm)))
    {
      let open = self.eat();
      let subpatterns = self.parse_comma_list(
        K::CloseParenToken,
        false,
        false,
        |p| p.is_possible_subpattern_element(),
        |p| p.parse_subpattern_element(),
      )?;
      let close = self.expect(K::CloseParenToken)?;
      let property = self.parse_property_pattern_clause_opt(in_switch_arm)?;
      let designation = self.try_parse_simple_designation(in_switch_arm)?;
      if ty.is_absent()
        && property.is_absent()
        && designation.is_absent()
        && self.slot_count(subpatterns) == 1
      {
        let subpattern = self.slot(subpatterns, 0);
        if self.slot(subpattern, 0).is_absent() {
          let pattern = self.slot(subpattern, 1);
          if self.kind_of(pattern) == K::ConstantPattern {
            let expression = self.slot(pattern, 0);
            let expression = self.node(K::ParenthesizedExpression, &[open, expression, close]);
            let expression = self.parse_expression_continued(expression, precedence)?;
            return Ok(Some(self.node(K::ConstantPattern, &[expression])));
          }
          return Ok(Some(self.node(K::ParenthesizedPattern, &[open, pattern, close])));
        }
      }
      let positional = self.node(K::PositionalPatternClause, &[open, subpatterns, close]);
      return Ok(Some(self.node(K::RecursivePattern, &[ty, positional, property, designation])));
    }
    let property = self.parse_property_pattern_clause_opt(in_switch_arm)?;
    if !property.is_absent() {
      let designation = self.try_parse_simple_designation(in_switch_arm)?;
      return Ok(Some(self.node(K::RecursivePattern, &[ty, Elem::ABSENT, property, designation])));
    }
    if !ty.is_absent() {
      let designation = self.try_parse_simple_designation(in_switch_arm)?;
      if !designation.is_absent() {
        return Ok(Some(self.node(K::DeclarationPattern, &[ty, designation])));
      }
      if self.convert_type_to_expression(ty, false) {
        let expression = self.parse_expression_continued(ty, precedence)?;
        return Ok(Some(self.node(K::ConstantPattern, &[expression])));
      }
      return Ok(Some(self.node(K::TypePattern, &[ty])));
    }
    Ok(None)
  }

  /// The `parsePropertyPatternClause` of `ParsePatternContinued`.
  fn parse_property_pattern_clause_opt(&mut self, in_switch_arm: bool) -> PResult<Elem> {
    if self.is_true_identifier()
      && self.is_valid_pattern_designation(in_switch_arm)
      && self.peek_kind(1) == K::OpenBraceToken
    {
      self.error("The designator must come after the property pattern")?;
      self.eat();
    }
    if self.kind() != K::OpenBraceToken {
      return Ok(Elem::ABSENT);
    }
    let open = self.eat();
    let subpatterns = self.parse_comma_list(
      K::CloseBraceToken,
      true,
      false,
      |p| p.is_possible_subpattern_element(),
      |p| p.parse_subpattern_element(),
    )?;
    let close = self.expect(K::CloseBraceToken)?;
    Ok(self.node(K::PropertyPatternClause, &[open, subpatterns, close]))
  }

  /// Roslyn's `TryParseSimpleDesignation`.
  fn try_parse_simple_designation(&mut self, in_switch_arm: bool) -> PResult<Elem> {
    if self.is_true_identifier() && self.is_valid_pattern_designation(in_switch_arm) {
      return self.parse_simple_designation();
    }
    Ok(Elem::ABSENT)
  }

  /// Roslyn's `IsValidPatternDesignation`.
  fn is_valid_pattern_designation(&mut self, in_switch_arm: bool) -> bool {
    if self.kind() != K::IdentifierToken {
      return false;
    }
    match self.ckind() {
      K::WhenKeyword => !in_switch_arm,
      K::AndKeyword | K::OrKeyword => match self.peek_kind(1) {
        K::CloseBraceToken
        | K::CloseBracketToken
        | K::CloseParenToken
        | K::CommaToken
        | K::SemicolonToken
        | K::QuestionToken
        | K::ColonToken => true,
        K::LessThanEqualsToken
        | K::LessThanToken
        | K::GreaterThanEqualsToken
        | K::GreaterThanToken
        | K::IdentifierToken
        | K::OpenBraceToken
        | K::OpenParenToken
        | K::OpenBracketToken => false,
        next => {
          if binary_expression(next) != K::None {
            return true;
          }
          self.lookahead(|p| {
            p.skip();
            !p.can_start_expression()
          })
        }
      },
      _ => true,
    }
  }

  /// Roslyn's `ParseExpressionOrPatternForSwitchStatement`.
  pub(super) fn parse_expression_or_pattern_for_switch_statement(&mut self) -> PResult<Elem> {
    let save = self.term;
    self.term |= term::IS_EXPRESSION_OR_PATTERN_IN_CASE_LABEL_OF_SWITCH_STATEMENT;
    let pattern = self.parse_pattern(Precedence::Conditional, false, true);
    self.term = save;
    let pattern = pattern?;
    Ok(self.convert_pattern_to_expression_if_possible(pattern, false))
  }

  /// Roslyn's `ParseSubpatternElement`.
  fn parse_subpattern_element(&mut self) -> PResult<Elem> {
    let mut pattern = self.parse_pattern(Precedence::Conditional, false, false)?;
    let mut expression_colon = Elem::ABSENT;
    if self.kind() == K::ColonToken {
      let expression = self.convert_pattern_to_expression_if_possible(pattern, true);
      if !is_pattern_kind(self.kind_of(expression)) {
        let colon = self.eat();
        let kind = if self.kind_of(expression) == K::IdentifierName {
          K::NameColon
        } else {
          K::ExpressionColon
        };
        expression_colon = self.node(kind, &[expression, colon]);
        pattern = self.parse_pattern(Precedence::Conditional, false, false)?;
      }
    }
    Ok(self.node(K::Subpattern, &[expression_colon, pattern]))
  }

  /// Roslyn's `IsPossibleSubpatternElement`.
  pub(super) fn is_possible_subpattern_element(&mut self) -> bool {
    self.can_start_expression()
      || matches!(
        self.kind(),
        K::OpenBraceToken
          | K::OpenBracketToken
          | K::LessThanToken
          | K::LessThanEqualsToken
          | K::GreaterThanToken
          | K::GreaterThanEqualsToken
      )
  }

  /// Roslyn's `ParseSwitchExpression`.
  pub(super) fn parse_switch_expression(&mut self, governing: Elem, switch: Elem) -> PResult<Elem> {
    let open = self.expect(K::OpenBraceToken)?;
    let mark = self.mark();
    while self.kind() != K::CloseBraceToken {
      let before = self.pos();
      if self.kind() == K::CaseKeyword {
        self.error("'case' is not valid in a switch expression arm")?;
        self.eat();
      }
      let save = self.term;
      self.term |= term::IS_PATTERN_IN_SWITCH_EXPRESSION_ARM;
      let pattern = self.parse_pattern(Precedence::Coalescing, false, true);
      self.term = save;
      let pattern = pattern?;
      let when = self.parse_when_clause(Precedence::Coalescing)?;
      let arrow = if self.kind() == K::ColonToken {
        self.error("=> expected")?;
        self.eat_as(K::EqualsGreaterThanToken)
      } else {
        self.expect(K::EqualsGreaterThanToken)?
      };
      let expression = self.parse_expression_core()?;
      if self.pos() == before && self.kind() != K::CommaToken {
        break;
      }
      let arm = self.node(K::SwitchExpressionArm, &[pattern, when, arrow, expression]);
      self.push(arm);
      if self.kind() != K::CloseBraceToken {
        let comma = if self.kind() == K::SemicolonToken {
          self.error("',' expected")?;
          self.eat_as(K::CommaToken)
        } else {
          self.expect(K::CommaToken)?
        };
        self.push(comma);
        if self.kind() == K::EndOfFileToken {
          break;
        }
      }
    }
    let arms = self.list(mark);
    let close = self.expect(K::CloseBraceToken)?;
    Ok(self.node(K::SwitchExpression, &[governing, switch, open, arms, close]))
  }

  /// Roslyn's `ParseListPattern`.
  fn parse_list_pattern(&mut self, in_switch_arm: bool) -> PResult<Elem> {
    let open = self.eat();
    let patterns = self.parse_comma_list(
      K::CloseBracketToken,
      true,
      false,
      |p| p.is_possible_subpattern_element(),
      |p| p.parse_pattern(Precedence::Conditional, false, false),
    )?;
    let close = self.expect(K::CloseBracketToken)?;
    let designation = self.try_parse_simple_designation(in_switch_arm)?;
    Ok(self.node(K::ListPattern, &[open, patterns, close, designation]))
  }
}
