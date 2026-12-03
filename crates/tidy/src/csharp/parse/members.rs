//! Modifiers, type declarations, and the dispatch of members: Roslyn's `ParseModifiers`, `ParseMainTypeDeclaration`,
//! `ParseMemberDeclaration` and `ParseMemberDeclarationOrStatement`.

use super::decls::{Modifier, can_start_member, is_contextual_keyword, modifier_kind};
use super::parser::{K, PResult, Parser, term};
use super::types::ScanTypeFlags;
use crate::csharp::syntax::Elem;

impl Parser<'_> {
  // ───────────────────────────── modifiers ─────────────────────────────

  /// Roslyn's `ParseModifiers`: pushes the modifiers to the scratch stack, and tells whether a type declaration may
  /// follow.
  pub(super) fn parse_modifiers(&mut self, top_level: bool) -> PResult<bool> {
    let mut possible_type = true;
    loop {
      let modifier = modifier_kind(self.kind(), self.ckind());
      let token = match modifier {
        Modifier::None => {
          let scoped = self.parse_possible_scoped_keyword(false, false)?;
          if !scoped.is_absent() {
            possible_type = false;
            self.push(scoped);
          }
          return Ok(possible_type);
        }
        Modifier::Partial => {
          if !self.is_current_token_definitely_partial_modifier(false) {
            return Ok(possible_type);
          }
          self.eat_keyword()
        }
        Modifier::Ref => {
          if self.is_ref_returning_member()
            || (top_level && !self.should_consume_ref_at_top_level())
          {
            return Ok(possible_type);
          }
          self.eat()
        }
        Modifier::Async => {
          if !self.should_contextual_keyword_be_treated_as_modifier(false) {
            return Ok(possible_type);
          }
          self.eat_keyword()
        }
        Modifier::File | Modifier::Closed | Modifier::Required | Modifier::Safe => {
          if top_level && !self.should_contextual_keyword_be_treated_as_modifier(false) {
            return Ok(possible_type);
          }
          self.eat_keyword()
        }
        Modifier::Other => self.eat(),
      };
      self.push(token);
    }
  }

  /// Roslyn's `isRefReturningMember` of `ParseModifiers`.
  fn is_ref_returning_member(&mut self) -> bool {
    if self.is_enabled_record_or_union_keyword(self.peek_ckind(1)) {
      return false;
    }
    self.is_type_followed_by_member_name()
  }

  /// Roslyn's `shouldConsumeRefAtTopLevel` of `ParseModifiers`.
  fn should_consume_ref_at_top_level(&mut self) -> bool {
    self.lookahead(|p| {
      p.eat();
      while modifier_kind(p.kind(), p.ckind()) != Modifier::None {
        p.eat();
      }
      matches!(p.ckind(), K::RecordKeyword | K::UnionKeyword | K::ExtensionKeyword)
        || p.is_type_declaration_start()
    })
  }

  /// Roslyn's `ParseAccessorModifiers`: pushes them to the scratch stack.
  pub(super) fn parse_accessor_modifiers(&mut self) {
    while modifier_kind(self.kind(), self.ckind()) != Modifier::None
      || self.ckind() == K::ScopedKeyword
    {
      let token = if self.kind() == K::IdentifierToken { self.eat_keyword() } else { self.eat() };
      self.push(token);
    }
  }

  /// Roslyn's `ShouldContextualKeywordBeTreatedAsModifier`.
  pub(super) fn should_contextual_keyword_be_treated_as_modifier(
    &mut self,
    statement: bool,
  ) -> bool {
    let next = *self.peek(1);
    if is_non_contextual_modifier(next.kind, next.contextual) {
      return true;
    }
    self.lookahead(|p| {
      p.eat();
      if !statement && p.is_current_token_definitely_partial_modifier(false) {
        return true;
      }
      if !statement {
        let kind = p.kind();
        if is_type_modifier_or_type_keyword(kind)
          || kind == K::EventKeyword
          || (matches!(kind, K::ExplicitKeyword | K::ImplicitKeyword)
            && p.peek_kind(1) == K::OperatorKeyword)
        {
          return true;
        }
      }
      if p.scan_type(false) != ScanTypeFlags::NotType {
        if p.is_possible_member_name() {
          return true;
        }
        let kind = p.kind();
        if matches!(kind, K::EndOfFileToken | K::CloseBraceToken)
          || is_predefined_type(kind)
          || is_non_contextual_modifier(kind, p.ckind())
          || p.is_type_or_namespace_declaration_start()
          || (!statement && kind == K::OperatorKeyword)
        {
          return true;
        }
      }
      false
    })
  }

  fn is_type_or_namespace_declaration_start(&mut self) -> bool {
    self.is_type_declaration_start() || self.kind() == K::NamespaceKeyword
  }

  /// Roslyn's `IsEnabledRecordOrUnionKeyword`: with the preview language, both are.
  pub(super) fn is_enabled_record_or_union_keyword(&self, contextual: K) -> bool {
    matches!(contextual, K::RecordKeyword | K::UnionKeyword)
  }

  /// Roslyn's `IsCurrentTokenDefinitelyPartialModifier`.
  pub(super) fn is_current_token_definitely_partial_modifier(&mut self, only_types: bool) -> bool {
    if self.ckind() != K::PartialKeyword {
      return false;
    }
    if self.is_unambiguous_anonymous_function_modifier_list_followed_by_open_paren() {
      return false;
    }
    let in_type = self.lookahead(|p| {
      while modifier_kind(p.kind(), p.ckind()) != Modifier::None {
        p.eat();
      }
      p.is_type_or_namespace_declaration_start()
    });
    if in_type {
      return true;
    }
    if only_types {
      return false;
    }
    self.lookahead(|p| {
      p.eat();
      let identifier_open_paren = |p: &Parser<'_>, at: usize| {
        p.peek_kind(at) == K::IdentifierToken && p.peek_kind(at + 1) == K::OpenParenToken
      };
      if identifier_open_paren(p, 0) {
        return true;
      }
      while modifier_kind(p.kind(), p.ckind()) != Modifier::None {
        if p.kind() != K::IdentifierToken {
          return true;
        }
        if identifier_open_paren(p, 1) {
          return true;
        }
        if p.is_type_followed_by_member_name() {
          return true;
        }
        p.eat();
      }
      if matches!(p.kind(), K::EventKeyword | K::ImplicitKeyword | K::ExplicitKeyword) {
        return true;
      }
      p.is_type_followed_by_member_name()
    })
  }

  /// Roslyn's `IsTypeFollowedByMemberName`.
  pub(super) fn is_type_followed_by_member_name(&mut self) -> bool {
    self.lookahead(|p| p.scan_type(false) != ScanTypeFlags::NotType && p.is_possible_member_name())
  }

  /// Roslyn's `IsPossibleMemberName`.
  pub(super) fn is_possible_member_name(&self) -> bool {
    match self.kind() {
      K::IdentifierToken => {
        !(self.ckind() == K::GlobalKeyword && self.peek_kind(1) == K::UsingKeyword)
      }
      K::ThisKeyword => true,
      _ => false,
    }
  }

  // ───────────────────────────── type declarations ─────────────────────────────

  /// Roslyn's `IsTypeDeclarationStart`.
  pub(super) fn is_type_declaration_start(&mut self) -> bool {
    match self.kind() {
      K::ClassKeyword | K::EnumKeyword | K::InterfaceKeyword | K::StructKeyword => true,
      K::DelegateKeyword => !self.is_function_pointer_start(),
      K::IdentifierToken => {
        self.is_enabled_record_or_union_keyword(self.ckind()) || self.is_extension_container_start()
      }
      _ => false,
    }
  }

  /// Roslyn's `IsExtensionContainerStart`.
  pub(super) fn is_extension_container_start(&self) -> bool {
    self.ckind() == K::ExtensionKeyword
  }

  /// Roslyn's `ParseTypeDeclaration`, with the modifiers on the scratch stack from `modifiers`.
  fn parse_type_declaration(&mut self, attributes: Elem, modifiers: usize) -> PResult<Elem> {
    match self.kind() {
      K::DelegateKeyword => self.parse_delegate_declaration(attributes, modifiers),
      K::EnumKeyword => self.parse_enum_declaration(attributes, modifiers),
      _ => self.parse_main_type_declaration(attributes, modifiers),
    }
  }

  /// Roslyn's `ParseMainTypeDeclaration`: classes, structs, interfaces, records, unions and extensions.
  pub(super) fn parse_main_type_declaration(
    &mut self,
    attributes: Elem,
    modifiers: usize,
  ) -> PResult<Elem> {
    let mut record_modifier = Elem::ABSENT;
    let keyword_kind;
    let keyword = if self.ckind() == K::RecordKeyword {
      keyword_kind = K::RecordKeyword;
      let keyword = self.eat_keyword();
      if matches!(self.kind(), K::ClassKeyword | K::StructKeyword) {
        record_modifier = self.eat();
      }
      keyword
    } else if matches!(self.kind(), K::StructKeyword | K::ClassKeyword)
      && self.peek_ckind(1) == K::RecordKeyword
      && self.peek_kind(2) == K::IdentifierToken
    {
      self.error("Misplaced 'record'")?;
      keyword_kind = K::RecordKeyword;
      self.eat()
    } else {
      keyword_kind = if self.kind() == K::IdentifierToken { self.ckind() } else { self.kind() };
      self.eat_keyword()
    };
    let extension = keyword_kind == K::ExtensionKeyword;
    let union = keyword_kind == K::UnionKeyword;
    let outer = self.term;
    self.term |= term::IS_END_OF_TYPE_SIGNATURE;
    let save = self.term;
    self.term |= term::IS_POSSIBLE_AGGREGATE_CLAUSE_START_OR_STOP;
    let name = if extension {
      if self.kind() == K::IdentifierToken {
        self.error("An extension declaration cannot have a name")?;
        self.eat();
      }
      Elem::ABSENT
    } else {
      self.parse_identifier_token()?
    };
    let type_parameters = self.parse_type_parameter_list()?;
    let parameters = if self.kind() == K::OpenParenToken || extension {
      self.parse_parenthesized_parameter_list(extension || union)?
    } else {
      Elem::ABSENT
    };
    let base_list = if extension { Elem::ABSENT } else { self.parse_base_list()? };
    self.term = save;
    let constraints = if self.ckind() == K::WhereKeyword {
      self.parse_type_parameter_constraint_clauses()?
    } else {
      Elem::ABSENT
    };
    self.term = outer;
    let (open, members, close, semicolon);
    if self.kind() == K::SemicolonToken {
      semicolon = self.eat();
      open = Elem::ABSENT;
      members = Elem::ABSENT;
      close = Elem::ABSENT;
    } else {
      open = self.expect(K::OpenBraceToken)?;
      let mark = self.mark();
      loop {
        let kind = self.kind();
        if can_start_member(kind) {
          let save = self.term;
          self.term |= term::IS_POSSIBLE_MEMBER_START_OR_STOP;
          let before = self.pos();
          match self.parse_member_declaration(keyword_kind)? {
            Some(member) => self.push(member),
            None => {
              self.error("Invalid token in a member declaration")?;
              if self.pos() == before {
                self.eat();
              }
            }
          }
          self.term = save;
        } else if matches!(kind, K::CloseBraceToken | K::EndOfFileToken) || self.is_terminator() {
          break;
        } else {
          self.error("Invalid token in a member declaration")?;
          self.eat();
        }
      }
      members = self.list(mark);
      close = self.expect(K::CloseBraceToken)?;
      semicolon = self.try_eat(K::SemicolonToken);
    }
    let modifiers = self.list(modifiers);
    Ok(match keyword_kind {
      K::RecordKeyword => {
        let kind = if self.kind_of(record_modifier) == K::StructKeyword {
          K::RecordStructDeclaration
        } else {
          K::RecordDeclaration
        };
        self.node(
          kind,
          &[
            attributes,
            modifiers,
            keyword,
            record_modifier,
            name,
            type_parameters,
            parameters,
            base_list,
            constraints,
            open,
            members,
            close,
            semicolon,
          ],
        )
      }
      K::ExtensionKeyword => self.node(
        K::ExtensionBlockDeclaration,
        &[
          attributes,
          modifiers,
          keyword,
          type_parameters,
          parameters,
          constraints,
          open,
          members,
          close,
          semicolon,
        ],
      ),
      _ => {
        let kind = match keyword_kind {
          K::ClassKeyword => K::ClassDeclaration,
          K::StructKeyword => K::StructDeclaration,
          K::UnionKeyword => K::UnionDeclaration,
          _ => K::InterfaceDeclaration,
        };
        self.node(
          kind,
          &[
            attributes,
            modifiers,
            keyword,
            name,
            type_parameters,
            parameters,
            base_list,
            constraints,
            open,
            members,
            close,
            semicolon,
          ],
        )
      }
    })
  }

  /// Roslyn's `IsPossibleAggregateClauseStartOrStop`.
  pub(super) fn is_possible_aggregate_clause_start_or_stop(&self) -> bool {
    matches!(self.kind(), K::ColonToken | K::OpenBraceToken)
      || self.is_current_token_where_of_constraint_clause()
  }

  /// Roslyn's `ParseBaseList`.
  fn parse_base_list(&mut self) -> PResult<Elem> {
    if self.kind() != K::ColonToken {
      return Ok(Elem::ABSENT);
    }
    let colon = self.eat();
    let mark = self.mark();
    let first = self.parse_type(0)?;
    let base = if self.kind() == K::OpenParenToken {
      let arguments = self.parse_parenthesized_argument_list()?;
      self.node(K::PrimaryConstructorBaseType, &[first, arguments])
    } else {
      self.node(K::SimpleBaseType, &[first])
    };
    self.push(base);
    while !matches!(self.kind(), K::OpenBraceToken | K::SemicolonToken)
      && !self.is_current_token_where_of_constraint_clause()
    {
      if self.kind() == K::CommaToken
        || (modifier_kind(self.kind(), self.ckind()) == Modifier::None && self.is_possible_type())
      {
        let comma = self.expect(K::CommaToken)?;
        self.push(comma);
        let ty = self.parse_type(0)?;
        let base = self.node(K::SimpleBaseType, &[ty]);
        self.push(base);
        continue;
      }
      self.error("'{' expected")?;
      break;
    }
    let types = self.list(mark);
    Ok(self.node(K::BaseList, &[colon, types]))
  }

  /// Roslyn's `IsCurrentTokenWhereOfConstraintClause`.
  pub(super) fn is_current_token_where_of_constraint_clause(&self) -> bool {
    self.ckind() == K::WhereKeyword
      && self.peek_kind(1) == K::IdentifierToken
      && self.peek_kind(2) == K::ColonToken
  }

  /// Roslyn's `ParseTypeParameterConstraintClauses`.
  pub(super) fn parse_type_parameter_constraint_clauses(&mut self) -> PResult<Elem> {
    let mark = self.mark();
    while self.ckind() == K::WhereKeyword {
      let clause = self.parse_type_parameter_constraint_clause()?;
      self.push(clause);
    }
    Ok(self.list(mark))
  }

  fn parse_type_parameter_constraint_clause(&mut self) -> PResult<Elem> {
    let where_keyword = self.expect_contextual(K::WhereKeyword)?;
    let name = if self.is_true_identifier() {
      self.parse_identifier_name()?
    } else {
      self.error("Identifier expected")?;
      self.missing_identifier_name()?
    };
    let colon = self.expect(K::ColonToken)?;
    let mark = self.mark();
    if self.kind() == K::OpenBraceToken || self.is_current_token_where_of_constraint_clause() {
      self.error("Type expected")?;
    } else {
      let mut constraint = self.parse_type_parameter_constraint()?;
      self.push(constraint);
      loop {
        if self.kind() == K::OpenBraceToken
          || (self.term & term::IS_END_OF_TYPE_SIGNATURE != 0 && self.kind() == K::SemicolonToken)
          || self.kind() == K::EqualsGreaterThanToken
          || self.ckind() == K::WhereKeyword
        {
          break;
        }
        let comma = self.kind() == K::CommaToken;
        if comma || self.is_possible_type_parameter_constraint() {
          let separator = self.expect(K::CommaToken)?;
          if self.kind_of(constraint) == K::AllowsConstraintClause
            && comma
            && !self.is_possible_type_parameter_constraint()
          {
            self.error("Unexpected token ','")?;
            break;
          }
          self.push(separator);
          if self.is_current_token_where_of_constraint_clause() {
            self.error("Type expected")?;
            break;
          }
          constraint = self.parse_type_parameter_constraint()?;
          self.push(constraint);
        } else {
          if !(self.kind() == K::OpenBraceToken
            || self.is_current_token_where_of_constraint_clause()
            || self.is_terminator())
          {
            self.error("',' expected")?;
          }
          break;
        }
      }
    }
    let constraints = self.list(mark);
    Ok(self.node(K::TypeParameterConstraintClause, &[where_keyword, name, colon, constraints]))
  }

  /// Roslyn's `IsPossibleTypeParameterConstraint`.
  fn is_possible_type_parameter_constraint(&mut self) -> bool {
    match self.kind() {
      K::NewKeyword | K::ClassKeyword | K::StructKeyword | K::DefaultKeyword => true,
      K::IdentifierToken => {
        (self.ckind() == K::AllowsKeyword && self.peek_kind(1) == K::RefKeyword)
          || self.is_true_identifier()
      }
      kind => is_predefined_type(kind),
    }
  }

  fn parse_type_parameter_constraint(&mut self) -> PResult<Elem> {
    match self.kind() {
      K::NewKeyword => {
        let new = self.eat();
        let open = self.expect(K::OpenParenToken)?;
        let close = self.expect(K::CloseParenToken)?;
        Ok(self.node(K::ConstructorConstraint, &[new, open, close]))
      }
      K::StructKeyword => {
        let keyword = self.eat();
        if self.kind() == K::QuestionToken {
          self.error("Unexpected token '?'")?;
          self.eat();
        }
        Ok(self.node(K::StructConstraint, &[keyword, Elem::ABSENT]))
      }
      K::ClassKeyword => {
        let keyword = self.eat();
        let question = self.try_eat(K::QuestionToken);
        Ok(self.node(K::ClassConstraint, &[keyword, question]))
      }
      K::DefaultKeyword => {
        let keyword = self.eat();
        Ok(self.node(K::DefaultConstraint, &[keyword]))
      }
      K::EnumKeyword => {
        self.error("Enum constraints are not supported")?;
        let name = self.missing_identifier_name()?;
        self.eat();
        Ok(self.node(K::TypeConstraint, &[name]))
      }
      K::DelegateKeyword if self.peek_kind(1) != K::AsteriskToken => {
        self.error("Delegate constraints are not supported")?;
        let name = self.missing_identifier_name()?;
        self.eat();
        Ok(self.node(K::TypeConstraint, &[name]))
      }
      _ if self.ckind() == K::AllowsKeyword && self.peek_kind(1) == K::RefKeyword => {
        let allows = self.expect_contextual(K::AllowsKeyword)?;
        let mark = self.mark();
        loop {
          let ref_keyword = self.expect(K::RefKeyword)?;
          let struct_keyword = self.expect(K::StructKeyword)?;
          let constraint = self.node(K::RefStructConstraint, &[ref_keyword, struct_keyword]);
          self.push(constraint);
          if self.kind() == K::CommaToken && self.peek_kind(1) == K::RefKeyword {
            let comma = self.eat();
            self.push(comma);
            continue;
          }
          break;
        }
        let constraints = self.list(mark);
        Ok(self.node(K::AllowsConstraintClause, &[allows, constraints]))
      }
      _ => {
        let ty = self.parse_type(0)?;
        Ok(self.node(K::TypeConstraint, &[ty]))
      }
    }
  }

  // ───────────────────────────── members ─────────────────────────────

  /// Roslyn's `ParseMemberDeclaration`, in a type or namespace: `None` if nothing starts a member.
  pub(super) fn parse_member_declaration(&mut self, parent: K) -> PResult<Option<Elem>> {
    self.enter()?;
    let save = self.term;
    let result = self.parse_member_declaration_core(parent);
    self.term = save;
    self.leave();
    result
  }

  fn parse_member_declaration_core(&mut self, parent: K) -> PResult<Option<Elem>> {
    let attributes = self.parse_attribute_declarations(false)?;
    let modifiers = self.mark();
    let possible_type = self.parse_modifiers(false)?;
    if self.is_extension_container_start() {
      return self.parse_main_type_declaration(attributes, modifiers).map(Some);
    }
    if self.kind() == K::IdentifierToken && self.peek_kind(1) == K::OpenParenToken {
      return self.parse_constructor_declaration(attributes, modifiers).map(Some);
    }
    if self.kind() == K::TildeToken {
      return self.parse_destructor_declaration(attributes, modifiers).map(Some);
    }
    if self.kind() == K::ConstKeyword {
      return self.parse_constant_field_declaration(attributes, modifiers).map(Some);
    }
    if self.kind() == K::EventKeyword {
      return self.parse_event_declaration(attributes, modifiers, parent).map(Some);
    }
    if self.kind() == K::FixedKeyword {
      return self.parse_fixed_size_buffer_declaration(attributes, modifiers).map(Some);
    }
    if let Some(conversion) =
      self.try_parse_conversion_operator_declaration(attributes, modifiers)?
    {
      return Ok(Some(conversion));
    }
    if possible_type && self.is_type_declaration_start() {
      return self.parse_type_declaration(attributes, modifiers).map(Some);
    }
    let mut ty = self.parse_return_type()?;
    let mut after_type = self.checkpoint();
    if self.is_misplaced_modifier(ty) {
      self.error("Misplaced modifier")?;
    }
    loop {
      if self.kind_of(ty) != K::RefType
        && let Some(explicit) = self.is_operator_start(true)?
      {
        return self.parse_operator_declaration(attributes, modifiers, ty, explicit).map(Some);
      }
      if self.is_field_declaration(false, false) {
        return self.parse_normal_field_declaration(attributes, modifiers, ty).map(Some);
      }
      let (explicit, name, type_parameters) = self.parse_member_name(false)?;
      if explicit.is_absent() && name.is_absent() && type_parameters.is_absent() {
        // Roslyn makes an incomplete member, or a property without a name: both are errors.
        self.error("Invalid token in a member declaration")?;
        return Ok(None);
      }
      if self.reconsider_type_as_async_modifier(ty, name, type_parameters, modifiers) {
        self.rewind(&after_type);
        let identifier = self.slot(ty, 0);
        self.retype_token(identifier, K::AsyncKeyword);
        self.push(identifier);
        ty = self.parse_return_type()?;
        after_type = self.checkpoint();
        continue;
      }
      if let Some(member) = self.try_parse_indexer_or_property_declaration(
        attributes,
        modifiers,
        ty,
        explicit,
        name,
        type_parameters,
      )? {
        return Ok(Some(member));
      }
      return self
        .parse_method_declaration(attributes, modifiers, ty, explicit, name, type_parameters)
        .map(Some);
    }
  }

  /// Roslyn's `IsMisplacedModifier`, but for the `IsComplete` check, which valid types pass.
  pub(super) fn is_misplaced_modifier(&self, ty: Elem) -> bool {
    let _ = ty;
    modifier_kind(self.kind(), self.ckind()) != Modifier::None
      && !matches!(
        self.ckind(),
        K::PartialKeyword
          | K::AsyncKeyword
          | K::RequiredKeyword
          | K::FileKeyword
          | K::ClosedKeyword
          | K::SafeKeyword
      )
  }

  /// Roslyn's `ReconsiderTypeAsAsyncModifier`, and the checks of `ReconsideredTypeAsAsyncModifier`.
  fn reconsider_type_as_async_modifier(
    &self,
    ty: Elem,
    name: Elem,
    type_parameters: Elem,
    modifiers: usize,
  ) -> bool {
    if self.kind_of(ty) == K::RefType || name.is_absent() {
      return false;
    }
    let _ = type_parameters;
    if matches!(self.kind(), K::OpenParenToken | K::OpenBraceToken | K::EqualsGreaterThanToken) {
      return false;
    }
    if self.kind_of(ty) != K::IdentifierName || self.kind_of(name) != K::IdentifierToken {
      return false;
    }
    let identifier = self.slot(ty, 0);
    let Some(token) = identifier.as_token() else { return false };
    if self.token_text(token) != "async" {
      return false;
    }
    !self.scratch[modifiers..].iter().any(|it| self.kind_of(*it) == K::AsyncKeyword)
  }

  /// Roslyn's `TryParseIndexerOrPropertyDeclaration`.
  fn try_parse_indexer_or_property_declaration(
    &mut self,
    attributes: Elem,
    modifiers: usize,
    ty: Elem,
    explicit: Elem,
    name: Elem,
    type_parameters: Elem,
  ) -> PResult<Option<Elem>> {
    if self.kind_of(name) == K::ThisKeyword {
      return self
        .parse_indexer_declaration(attributes, modifiers, ty, explicit, name, type_parameters)
        .map(Some);
    }
    if self.is_start_of_property_body(0) {
      let name = if name.is_absent() {
        self.error("Identifier expected")?;
        self.missing(K::IdentifierToken)?
      } else {
        name
      };
      return self
        .parse_property_declaration(attributes, modifiers, ty, explicit, name, type_parameters)
        .map(Some);
    }
    Ok(None)
  }

  /// Roslyn's `IsStartOfPropertyBody`.
  pub(super) fn is_start_of_property_body(&self, index: usize) -> bool {
    match self.peek_kind(index) {
      K::OpenBraceToken | K::EqualsGreaterThanToken => true,
      K::SemicolonToken => {
        matches!(self.peek_kind(index + 1), K::OpenBraceToken | K::EqualsGreaterThanToken)
      }
      _ => false,
    }
  }

  /// Roslyn's `IsFieldDeclaration`.
  pub(super) fn is_field_declaration(&self, event: bool, global_script: bool) -> bool {
    if self.kind() != K::IdentifierToken {
      return false;
    }
    if self.ckind() == K::GlobalKeyword && self.peek_kind(1) == K::UsingKeyword {
      return false;
    }
    if !global_script && self.is_start_of_property_body(1) {
      return false;
    }
    match self.peek_kind(1) {
      K::DotToken
      | K::ColonColonToken
      | K::LessThanToken
      | K::OpenBraceToken
      | K::EqualsGreaterThanToken => false,
      K::OpenParenToken => event,
      _ => true,
    }
  }
}

/// Roslyn's `IsNonContextualModifier`.
fn is_non_contextual_modifier(kind: K, contextual: K) -> bool {
  !is_contextual_keyword(contextual) && modifier_kind(kind, contextual) != Modifier::None
}

/// Roslyn's `IsTypeModifierOrTypeKeyword`.
pub(super) fn is_type_modifier_or_type_keyword(kind: K) -> bool {
  matches!(
    kind,
    K::EnumKeyword
      | K::DelegateKeyword
      | K::ClassKeyword
      | K::InterfaceKeyword
      | K::StructKeyword
      | K::AbstractKeyword
      | K::InternalKeyword
      | K::NewKeyword
      | K::PrivateKeyword
      | K::ProtectedKeyword
      | K::PublicKeyword
      | K::SealedKeyword
      | K::StaticKeyword
      | K::UnsafeKeyword
  )
}

/// Roslyn's `SyntaxFacts.IsPredefinedType`.
pub(super) fn is_predefined_type(kind: K) -> bool {
  matches!(
    kind,
    K::BoolKeyword
      | K::ByteKeyword
      | K::SByteKeyword
      | K::IntKeyword
      | K::UIntKeyword
      | K::ShortKeyword
      | K::UShortKeyword
      | K::LongKeyword
      | K::ULongKeyword
      | K::FloatKeyword
      | K::DoubleKeyword
      | K::DecimalKeyword
      | K::StringKeyword
      | K::CharKeyword
      | K::ObjectKeyword
      | K::VoidKeyword
  )
}
