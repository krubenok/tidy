//! Query expressions: Roslyn's `ParseQueryExpression` and its clauses.

use super::expressions::{Precedence, is_ordering_direction};
use super::members::is_predefined_type;
use super::parser::{K, PResult, Parser};
use super::types::ScanTypeFlags;
use crate::csharp::syntax::Elem;

impl Parser<'_> {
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
}
