//! Declarations: the compilation unit, namespaces, usings, attributes, modifiers, types and their members. A port
//! of the first part of Roslyn's `LanguageParser`.

use super::parser::{K, PResult, Parser, term};
use crate::csharp::syntax::Elem;

/// Roslyn's `NamespaceParts`: the parts of a namespace's body, in the order they may come.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Parts {
  None,
  ExternAliases,
  Usings,
  GlobalAttributes,
  MembersAndStatements,
  TypesAndNamespaces,
  TopLevelStatementsAfterTypesAndNamespaces,
}

/// The lists of a namespace's body, as marks on the scratch stack... but they interleave, so they're kept apart.
#[derive(Default)]
struct Body {
  externs: Vec<Elem>,
  usings: Vec<Elem>,
  attributes: Vec<Elem>,
  members: Vec<Elem>,
}

/// Roslyn's `DeclarationModifiers`, as far as the parser tells them apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Modifier {
  None,
  Partial,
  Async,
  Ref,
  File,
  Closed,
  Required,
  Safe,
  Other,
}

/// Roslyn's `GetModifierExcludingScoped`.
pub(super) fn modifier_kind(kind: K, contextual: K) -> Modifier {
  match kind {
    K::PublicKeyword
    | K::InternalKeyword
    | K::ProtectedKeyword
    | K::PrivateKeyword
    | K::SealedKeyword
    | K::AbstractKeyword
    | K::StaticKeyword
    | K::VirtualKeyword
    | K::ExternKeyword
    | K::NewKeyword
    | K::OverrideKeyword
    | K::ReadOnlyKeyword
    | K::VolatileKeyword
    | K::UnsafeKeyword => Modifier::Other,
    K::PartialKeyword => Modifier::Partial,
    K::AsyncKeyword => Modifier::Async,
    K::RefKeyword => Modifier::Ref,
    K::IdentifierToken => match contextual {
      K::PartialKeyword => Modifier::Partial,
      K::AsyncKeyword => Modifier::Async,
      K::RequiredKeyword => Modifier::Required,
      K::FileKeyword => Modifier::File,
      K::ClosedKeyword => Modifier::Closed,
      K::SafeKeyword => Modifier::Safe,
      _ => Modifier::None,
    },
    _ => Modifier::None,
  }
}

/// Roslyn's `SyntaxFacts.IsContextualKeyword`.
pub(super) fn is_contextual_keyword(kind: K) -> bool {
  matches!(
    kind,
    K::YieldKeyword
      | K::PartialKeyword
      | K::FromKeyword
      | K::GroupKeyword
      | K::JoinKeyword
      | K::IntoKeyword
      | K::LetKeyword
      | K::ByKeyword
      | K::WhereKeyword
      | K::SelectKeyword
      | K::GetKeyword
      | K::SetKeyword
      | K::AddKeyword
      | K::RemoveKeyword
      | K::OrderByKeyword
      | K::AliasKeyword
      | K::OnKeyword
      | K::EqualsKeyword
      | K::AscendingKeyword
      | K::DescendingKeyword
      | K::AssemblyKeyword
      | K::ModuleKeyword
      | K::TypeKeyword
      | K::GlobalKeyword
      | K::FieldKeyword
      | K::MethodKeyword
      | K::ParamKeyword
      | K::PropertyKeyword
      | K::TypeVarKeyword
      | K::NameOfKeyword
      | K::AsyncKeyword
      | K::AwaitKeyword
      | K::WhenKeyword
      | K::UnderscoreToken
      | K::VarKeyword
      | K::OrKeyword
      | K::AndKeyword
      | K::NotKeyword
      | K::WithKeyword
      | K::InitKeyword
      | K::RecordKeyword
      | K::ManagedKeyword
      | K::UnmanagedKeyword
      | K::RequiredKeyword
      | K::ScopedKeyword
      | K::FileKeyword
      | K::AllowsKeyword
      | K::ExtensionKeyword
      | K::UnionKeyword
      | K::ClosedKeyword
      | K::SafeKeyword
  )
}

/// Roslyn's `SyntaxFacts.IsKeywordKind`.
pub(super) fn is_keyword_kind(kind: K) -> bool {
  let value = kind as u16;
  (K::BoolKeyword as u16..=K::ImplicitKeyword as u16).contains(&value)
    || is_contextual_keyword(kind)
}

/// Roslyn's `IsTypeModifierOrTypeKeyword`.
fn is_type_modifier_or_type_keyword(kind: K) -> bool {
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

/// Roslyn's `IsMemberDeclarationOnlyValidWithinTypeDeclaration`.
fn is_type_only_member(kind: K) -> bool {
  matches!(
    kind,
    K::ConstructorDeclaration
      | K::ConversionOperatorDeclaration
      | K::DestructorDeclaration
      | K::EventDeclaration
      | K::EventFieldDeclaration
      | K::FieldDeclaration
      | K::IndexerDeclaration
      | K::MethodDeclaration
      | K::OperatorDeclaration
      | K::PropertyDeclaration
  )
}

/// Roslyn's `CanStartMember`.
pub(super) fn can_start_member(kind: K) -> bool {
  matches!(
    kind,
    K::AbstractKeyword
      | K::BoolKeyword
      | K::ByteKeyword
      | K::CharKeyword
      | K::ClassKeyword
      | K::ConstKeyword
      | K::DecimalKeyword
      | K::DelegateKeyword
      | K::DoubleKeyword
      | K::EnumKeyword
      | K::EventKeyword
      | K::ExternKeyword
      | K::FixedKeyword
      | K::FloatKeyword
      | K::IntKeyword
      | K::InterfaceKeyword
      | K::InternalKeyword
      | K::LongKeyword
      | K::NewKeyword
      | K::ObjectKeyword
      | K::OverrideKeyword
      | K::PrivateKeyword
      | K::ProtectedKeyword
      | K::PublicKeyword
      | K::ReadOnlyKeyword
      | K::SByteKeyword
      | K::SealedKeyword
      | K::ShortKeyword
      | K::StaticKeyword
      | K::StringKeyword
      | K::StructKeyword
      | K::UIntKeyword
      | K::ULongKeyword
      | K::UnsafeKeyword
      | K::UShortKeyword
      | K::VirtualKeyword
      | K::VoidKeyword
      | K::VolatileKeyword
      | K::IdentifierToken
      | K::TildeToken
      | K::OpenBracketToken
      | K::ImplicitKeyword
      | K::ExplicitKeyword
      | K::OpenParenToken
      | K::RefKeyword
  )
}

impl Parser<'_> {
  // ───────────────────────────── the compilation unit ─────────────────────────────

  /// Roslyn's `ParseCompilationUnitCore`.
  pub(super) fn parse_compilation_unit(&mut self) -> PResult<Elem> {
    let mut body = Body::default();
    self.parse_namespace_body(&mut body, K::CompilationUnit, true)?;
    let eof = self.expect(K::EndOfFileToken)?;
    let externs = self.list_of(&body.externs);
    let usings = self.list_of(&body.usings);
    let attributes = self.list_of(&body.attributes);
    let members = self.list_of(&body.members);
    Ok(self.node(K::CompilationUnit, &[externs, usings, attributes, members, eof]))
  }

  /// A list of elements kept apart from the scratch stack.
  fn list_of(&mut self, elems: &[Elem]) -> Elem {
    let mark = self.mark();
    self.scratch.extend_from_slice(elems);
    self.list(mark)
  }

  /// Roslyn's `ParseNamespaceBody` and `ParseNamespaceBodyWorker`, for valid code.
  fn parse_namespace_body(&mut self, body: &mut Body, parent: K, global: bool) -> PResult<()> {
    let save = self.term;
    self.term |= term::IS_NAMESPACE_MEMBER_START_OR_STOP;
    let mut seen = Parts::None;
    let mut type_only = false;
    loop {
      let before = self.pos;
      let kind = self.kind();
      if kind == K::OpenBracketToken && self.is_possible_global_attribute_declaration() {
        if let Some(attribute) =
          self.try_parse_attribute_declaration(parent == K::CompilationUnit)?
        {
          if !global || seen > Parts::GlobalAttributes {
            self.error(
              "Assembly and module attributes must precede all other elements defined in a file",
            )?;
          }
          body.attributes.push(attribute);
          seen = seen.max(Parts::GlobalAttributes);
          continue;
        }
      }
      match kind {
        K::NamespaceKeyword => {
          let attributes = Elem::ABSENT;
          let mark = self.mark();
          let namespace = self.parse_namespace_declaration(attributes, mark)?;
          self.add_member(body, &mut seen, namespace)?;
        }
        K::CloseBraceToken if !global => break,
        K::CloseBraceToken => {
          self.error("Type or namespace definition, or end-of-file expected")?;
          self.eat();
        }
        K::EndOfFileToken => break,
        K::ExternKeyword if !global || self.scan_extern_alias_directive() => {
          let directive = self.parse_extern_alias_directive()?;
          if seen > Parts::ExternAliases {
            self.error(
              "Extern alias declarations must precede all other elements defined in the namespace",
            )?;
          }
          body.externs.push(directive);
          seen = seen.max(Parts::ExternAliases);
        }
        K::UsingKeyword
          if !(global
            && (self.peek_kind(1) == K::OpenParenToken
              || self.is_possible_top_level_using_local_declaration_statement())) =>
        {
          self.parse_using_into(body, &mut seen)?;
        }
        K::IdentifierToken
          if self.ckind() == K::GlobalKeyword && self.peek_kind(1) == K::UsingKeyword =>
        {
          self.parse_using_into(body, &mut seen)?;
        }
        _ => {
          let member = if global {
            self.parse_member_declaration_or_statement(parent)?
          } else {
            self.parse_member_declaration(parent)?
          };
          match member {
            None => {
              self.error("Type or namespace definition, or end-of-file expected")?;
              self.eat();
            }
            Some(member) => {
              type_only |= is_type_only_member(self.kind_of(member));
              self.add_member(body, &mut seen, member)?;
            }
          }
        }
      }
      if self.pos == before {
        self.error("Unexpected token")?;
        self.eat();
      }
    }
    self.term = save;
    if type_only {
      // Roslyn moves members that only types may have into a type declaration before them, with an error.
      for pair in body.members.windows(2) {
        if is_type_only_member(self.kind_of(pair[1]))
          && self.is_type_declaration_without_semicolon(pair[0])
        {
          self.error("Invalid token '}' in a member declaration")?;
        }
      }
    }
    Ok(())
  }

  /// Whether a member is a class, struct, interface, record or union that ends with its `}`.
  fn is_type_declaration_without_semicolon(&self, member: Elem) -> bool {
    let kind = self.kind_of(member);
    if !matches!(
      kind,
      K::ClassDeclaration
        | K::StructDeclaration
        | K::InterfaceDeclaration
        | K::RecordDeclaration
        | K::RecordStructDeclaration
        | K::UnionDeclaration
        | K::ExtensionBlockDeclaration
    ) {
      return false;
    }
    let count = self.slot_count(member);
    let semicolon = self.slot(member, count - 1);
    let close = self.slot(member, count - 2);
    semicolon.is_absent() && !close.is_absent()
  }

  /// Adds a member to the body: Roslyn's `adjustStateAndReportStatementOutOfOrder`.
  fn add_member(&mut self, body: &mut Body, seen: &mut Parts, member: Elem) -> PResult<()> {
    match self.kind_of(member) {
      K::GlobalStatement => {
        if *seen < Parts::MembersAndStatements {
          *seen = Parts::MembersAndStatements;
        } else if *seen == Parts::TypesAndNamespaces {
          *seen = Parts::TopLevelStatementsAfterTypesAndNamespaces;
          self.error("Top-level statements must precede namespace and type declarations")?;
        }
      }
      K::NamespaceDeclaration
      | K::FileScopedNamespaceDeclaration
      | K::EnumDeclaration
      | K::StructDeclaration
      | K::UnionDeclaration
      | K::ClassDeclaration
      | K::InterfaceDeclaration
      | K::DelegateDeclaration
      | K::RecordDeclaration
      | K::RecordStructDeclaration => {
        *seen = (*seen).max(Parts::TypesAndNamespaces);
      }
      _ => *seen = (*seen).max(Parts::MembersAndStatements),
    }
    body.members.push(member);
    Ok(())
  }

  fn parse_using_into(&mut self, body: &mut Body, seen: &mut Parts) -> PResult<()> {
    let using = self.parse_using_directive()?;
    if *seen > Parts::Usings {
      self.error("A using clause must precede all other elements defined in the namespace except extern alias declarations")?;
    }
    body.usings.push(using);
    *seen = (*seen).max(Parts::Usings);
    Ok(())
  }

  /// Roslyn's `ParseNamespaceDeclarationCore`. The modifiers are on the scratch stack from `modifiers`.
  pub(super) fn parse_namespace_declaration(
    &mut self,
    attributes: Elem,
    modifiers: usize,
  ) -> PResult<Elem> {
    self.enter()?;
    let namespace = self.expect(K::NamespaceKeyword)?;
    let name = self.parse_qualified_name(0)?;
    let modifiers = self.list(modifiers);
    let result = if self.kind() == K::SemicolonToken {
      let semicolon = self.eat();
      let mut body = Body::default();
      self.parse_namespace_body(&mut body, K::FileScopedNamespaceDeclaration, false)?;
      let externs = self.list_of(&body.externs);
      let usings = self.list_of(&body.usings);
      let members = self.list_of(&body.members);
      self.node(
        K::FileScopedNamespaceDeclaration,
        &[attributes, modifiers, namespace, name, semicolon, externs, usings, members],
      )
    } else {
      let open = self.expect(K::OpenBraceToken)?;
      let mut body = Body::default();
      self.parse_namespace_body(&mut body, K::NamespaceDeclaration, false)?;
      let externs = self.list_of(&body.externs);
      let usings = self.list_of(&body.usings);
      let members = self.list_of(&body.members);
      let close = self.expect(K::CloseBraceToken)?;
      let semicolon = self.try_eat(K::SemicolonToken);
      self.node(
        K::NamespaceDeclaration,
        &[attributes, modifiers, namespace, name, open, externs, usings, members, close, semicolon],
      )
    };
    self.leave();
    Ok(result)
  }

  /// Roslyn's `IsPossibleNamespaceMemberDeclaration`.
  pub(super) fn is_possible_namespace_member_declaration(&mut self) -> bool {
    match self.kind() {
      K::ExternKeyword | K::UsingKeyword | K::NamespaceKeyword => true,
      K::IdentifierToken => self.is_current_token_definitely_partial_modifier(true),
      kind => is_type_modifier_or_type_keyword(kind) || kind == K::OpenBracketToken,
    }
  }

  /// Roslyn's `IsNamespaceMemberStartOrStop`.
  pub(super) fn is_namespace_member_start_or_stop(&mut self) -> bool {
    self.kind() == K::CloseBraceToken || self.is_possible_namespace_member_declaration()
  }

  /// Roslyn's `ScanExternAliasDirective`.
  fn scan_extern_alias_directive(&self) -> bool {
    self.kind() == K::ExternKeyword
      && self.peek_kind(1) == K::IdentifierToken
      && self.peek_ckind(1) == K::AliasKeyword
      && self.peek_kind(2) == K::IdentifierToken
      && self.peek_kind(3) == K::SemicolonToken
  }

  fn parse_extern_alias_directive(&mut self) -> PResult<Elem> {
    let extern_keyword = self.expect(K::ExternKeyword)?;
    let alias = self.expect_contextual(K::AliasKeyword)?;
    let name = self.parse_identifier_token()?;
    let semicolon = self.expect(K::SemicolonToken)?;
    Ok(self.node(K::ExternAliasDirective, &[extern_keyword, alias, name, semicolon]))
  }

  /// Roslyn's `ParseUsingDirective`.
  fn parse_using_directive(&mut self) -> PResult<Elem> {
    let global = if self.ckind() == K::GlobalKeyword { self.eat_keyword() } else { Elem::ABSENT };
    let using = self.expect(K::UsingKeyword)?;
    let static_keyword = self.try_eat(K::StaticKeyword);
    let unsafe_keyword = self.try_eat(K::UnsafeKeyword);
    if static_keyword.is_absent() && !unsafe_keyword.is_absent() && self.kind() == K::StaticKeyword
    {
      self.error("'static' must come before 'unsafe'")?;
    }
    let alias = if self.is_named_assignment() { self.parse_name_equals()? } else { Elem::ABSENT };
    let to_function_pointer = !alias.is_absent() && self.kind() == K::DelegateKeyword;
    if !to_function_pointer && self.is_possible_namespace_member_declaration() {
      self.error("Identifier expected")?;
    }
    let target =
      if alias.is_absent() { self.parse_qualified_name(0)? } else { self.parse_type(0)? };
    let semicolon = self.expect(K::SemicolonToken)?;
    Ok(self.node(
      K::UsingDirective,
      &[global, using, static_keyword, unsafe_keyword, alias, target, semicolon],
    ))
  }

  /// Roslyn's `IsNamedAssignment`: `x =`.
  pub(super) fn is_named_assignment(&mut self) -> bool {
    self.is_true_identifier() && self.peek_kind(1) == K::EqualsToken
  }

  pub(super) fn parse_name_equals(&mut self) -> PResult<Elem> {
    let identifier = self.parse_identifier_token()?;
    let name = self.node(K::IdentifierName, &[identifier]);
    let equals = self.expect(K::EqualsToken)?;
    Ok(self.node(K::NameEquals, &[name, equals]))
  }

  // ───────────────────────────── attributes ─────────────────────────────

  fn is_possible_global_attribute_declaration(&self) -> bool {
    self.kind() == K::OpenBracketToken
      && matches!(self.peek(1).contextual, K::AssemblyKeyword | K::ModuleKeyword)
      && self.peek(1).kind == K::IdentifierToken
      && self.peek_kind(2) == K::ColonToken
  }

  /// Roslyn's `IsPossibleAttributeDeclaration`.
  pub(super) fn is_possible_attribute_declaration(&mut self) -> bool {
    if self.kind() != K::OpenBracketToken {
      return false;
    }
    self.lookahead(|p| {
      p.eat();
      if p.is_true_identifier() || p.is_attribute_target() {
        return true;
      }
      !is_literal_token(p.kind())
    })
  }

  /// Roslyn's `ParseAttributeDeclarations`.
  pub(super) fn parse_attribute_declarations(&mut self, in_expression: bool) -> PResult<Elem> {
    let save = self.term;
    self.term |= term::IS_ATTRIBUTE_DECLARATION_TERMINATOR;
    if save == self.term {
      return Ok(Elem::ABSENT);
    }
    let mark = self.mark();
    while self.is_possible_attribute_declaration() {
      let Some(attribute) = self.try_parse_attribute_declaration(in_expression)? else { break };
      self.push(attribute);
    }
    self.term = save;
    Ok(self.list(mark))
  }

  /// Roslyn's `IsAttributeDeclarationTerminator`.
  pub(super) fn is_attribute_declaration_terminator(&mut self) -> bool {
    self.kind() == K::CloseBracketToken || self.is_possible_attribute_declaration()
  }

  /// Roslyn's `IsAttributeTarget`.
  fn is_attribute_target(&self) -> bool {
    is_some_word(self.kind()) && self.peek_kind(1) == K::ColonToken
  }

  /// Roslyn's `TryParseAttributeDeclaration`: `None` if, in an expression, it is a collection expression.
  pub(super) fn try_parse_attribute_declaration(
    &mut self,
    in_expression: bool,
  ) -> PResult<Option<Elem>> {
    let point = self.reset_point();
    let open = self.expect(K::OpenBracketToken)?;
    let target = if self.is_attribute_target() {
      let identifier = self.eat_keyword();
      let colon = self.expect(K::ColonToken)?;
      self.node(K::AttributeTargetSpecifier, &[identifier, colon])
    } else {
      Elem::ABSENT
    };
    let attributes = self.parse_comma_list(
      K::CloseBracketToken,
      true,
      true,
      |p| p.is_true_identifier(),
      |p| p.parse_attribute(),
    )?;
    let close = self.expect(K::CloseBracketToken)?;
    if in_expression
      && (matches!(self.kind(), K::DotToken | K::MinusGreaterThanToken)
        || (self.kind() == K::QuestionToken && self.peek_kind(1) == K::DotToken))
    {
      self.restore(point);
      return Ok(None);
    }
    self.release(point)?;
    Ok(Some(self.node(K::AttributeList, &[open, target, attributes, close])))
  }

  fn parse_attribute(&mut self) -> PResult<Elem> {
    let name = self.parse_qualified_name(0)?;
    let arguments = self.parse_attribute_argument_list()?;
    Ok(self.node(K::Attribute, &[name, arguments]))
  }

  fn parse_attribute_argument_list(&mut self) -> PResult<Elem> {
    if self.kind() != K::OpenParenToken {
      return Ok(Elem::ABSENT);
    }
    let open = self.eat();
    let arguments = self.parse_comma_list(
      K::CloseParenToken,
      false,
      false,
      |p| p.is_possible_expression(),
      |p| p.parse_attribute_argument(),
    )?;
    let close = self.expect(K::CloseParenToken)?;
    Ok(self.node(K::AttributeArgumentList, &[open, arguments, close]))
  }

  fn parse_attribute_argument(&mut self) -> PResult<Elem> {
    let (mut name_equals, mut name_colon) = (Elem::ABSENT, Elem::ABSENT);
    if self.kind() == K::IdentifierToken {
      match self.peek_kind(1) {
        K::EqualsToken => {
          let identifier = self.parse_identifier_token()?;
          let name = self.node(K::IdentifierName, &[identifier]);
          let equals = self.expect(K::EqualsToken)?;
          name_equals = self.node(K::NameEquals, &[name, equals]);
        }
        K::ColonToken => {
          let name = self.parse_identifier_name()?;
          let colon = self.expect(K::ColonToken)?;
          name_colon = self.node(K::NameColon, &[name, colon]);
        }
        _ => {}
      }
    }
    let expression = self.parse_expression_core()?;
    Ok(self.node(K::AttributeArgument, &[name_equals, name_colon, expression]))
  }

  /// Roslyn's `ParseCommaSeparatedSyntaxList`, for valid code: elements and commas up to `close`, which it doesn't
  /// eat.
  pub(super) fn parse_comma_list(
    &mut self,
    close: K,
    allow_trailing: bool,
    require_one: bool,
    is_possible: impl Fn(&mut Self) -> bool,
    parse: impl Fn(&mut Self) -> PResult<Elem>,
  ) -> PResult<Elem> {
    let mark = self.mark();
    let mut require_one = require_one;
    'again: loop {
      if require_one || self.kind() != close {
        if require_one || self.kind() == K::CommaToken || is_possible(self) {
          let element = parse(self)?;
          self.push(element);
          require_one = false;
          loop {
            if self.kind() == close {
              break 'again;
            }
            if self.kind() == K::CommaToken || is_possible(self) {
              let before = self.pos;
              let comma = self.expect(K::CommaToken)?;
              self.push(comma);
              if allow_trailing {
                if self.kind() == close {
                  break 'again;
                }
                if !is_possible(self) {
                  continue 'again;
                }
              }
              let element = parse(self)?;
              self.push(element);
              if self.pos == before {
                break 'again;
              }
              continue;
            }
            break 'again;
          }
        }
      }
      break;
    }
    Ok(self.list(mark))
  }
}

/// Roslyn's `IsSomeWord`: an identifier or a keyword.
pub(super) fn is_some_word(kind: K) -> bool {
  kind == K::IdentifierToken || is_keyword_kind(kind)
}

/// Roslyn's `SyntaxFacts.IsLiteralExpression` of a token's kind.
pub(super) fn is_literal_token(kind: K) -> bool {
  matches!(
    kind,
    K::StringLiteralToken
      | K::Utf8StringLiteralToken
      | K::SingleLineRawStringLiteralToken
      | K::Utf8SingleLineRawStringLiteralToken
      | K::MultiLineRawStringLiteralToken
      | K::Utf8MultiLineRawStringLiteralToken
      | K::CharacterLiteralToken
      | K::NumericLiteralToken
      | K::NullKeyword
      | K::TrueKeyword
      | K::FalseKeyword
      | K::ArgListKeyword
  )
}
