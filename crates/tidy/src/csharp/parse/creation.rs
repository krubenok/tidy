//! Creation expressions: `new`, anonymous types, arrays, object and collection initializers, `stackalloc`,
//! collection expressions and `with`.

use super::parser::{K, PResult, Parser};
use super::types::{ParseTypeMode, ScanTypeFlags};
use crate::csharp::syntax::Elem;

impl Parser<'_> {
  /// Roslyn's `ParseNewExpression`.
  pub(super) fn parse_new_expression(&mut self) -> PResult<Elem> {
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
  pub(super) fn parse_with_expression(&mut self, receiver: Elem, with: Elem) -> PResult<Elem> {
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
  pub(super) fn parse_stackalloc_expression(&mut self) -> PResult<Elem> {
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
}
