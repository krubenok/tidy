//! `InvocationExpression`: calls, and the member chains of calls and accesses, after Prettier's `member-chain`.

use super::super::prelude::*;

use super::super::syntax_node_extensions::{has_parent, utf16_len};
use std::ops::Range;

#[derive(Clone, Copy)]
struct PrintedNode<'a> {
  node: Node<'a>,
  doc: Doc<'a>,
}

type Groups = SmallVec<[Range<usize>; 8]>;

pub(crate) fn print<'a>(node: InvocationExpressionSyntax<'a>, c: &mut Context<'a>) -> Doc<'a> {
  print_member_chain(node.0, c)
}

pub(crate) fn print_member_chain<'a>(node: Node<'a>, c: &mut Context<'a>) -> Doc<'a> {
  let d = c.d;
  // Fast path for a single `a.b` access or `foo(x)` call without building chain vectors.
  if node.kind() == SyntaxKind::SimpleMemberAccessExpression {
    let member = MemberAccessExpressionSyntax(node);
    let expr = member.expression();
    let expr_kind = expr.kind();
    if !matches!(
      expr_kind,
      SyntaxKind::InvocationExpression
        | SyntaxKind::ElementAccessExpression
        | SyntaxKind::ConditionalAccessExpression
    ) && !nodes::is_member_access_expression(expr_kind)
      && !nodes::is_postfix_unary_expression(expr_kind)
    {
      let lhs = node::print(expr, c);
      let op = token::print(member.operator_token(), c);
      let name = node::print(member.name().0, c);
      return d.group(d.concat([lhs, d.concat([op, name])]));
    }
  } else if node.kind() == SyntaxKind::InvocationExpression {
    let invocation = InvocationExpressionSyntax(node);
    let expr = invocation.expression();
    if matches!(
      expr.kind(),
      SyntaxKind::IdentifierName
        | SyntaxKind::GenericName
        | SyntaxKind::PredefinedType
        | SyntaxKind::ThisExpression
        | SyntaxKind::BaseExpression
    ) {
      let lhs = node::print(expr, c);
      let args = argument_list::print(invocation.argument_list(), c);
      let doc = d.concat([lhs, args]);
      return if has_parent(node, |kind| kind == SyntaxKind::InterpolatedStringExpression) {
        d.group(doc)
      } else {
        d.concat([doc, Doc::Null, Doc::Null])
      };
    }
  }
  let parent = node.parent();
  let mut printed_nodes: SmallVec<[PrintedNode<'a>; 16]> = SmallVec::new();
  flatten_and_print_nodes(node, &mut printed_nodes, c);
  let printed = &printed_nodes[..];

  let groups = if printed.iter().any(|it| it.node.kind() == SyntaxKind::InvocationExpression) {
    group_printed_nodes_prettier_style(printed)
  } else {
    group_printed_nodes_on_lines(printed)
  };
  let one_line = || printed.iter().map(|it| it.doc);
  let group = |index: usize| &printed[groups[index].clone()];

  let should_merge_first_two_groups = should_merge_first_two_groups(printed, &groups, parent);
  let cutoff = if should_merge_first_two_groups { 3 } else { 2 };

  let force_one_line = (groups.len() <= cutoff
    && (groups.iter().skip(if should_merge_first_two_groups { 1 } else { 0 }).any(|range| {
      let last = printed[range.end - 1].node;
      !(matches!(last.kind(), SyntaxKind::InvocationExpression | SyntaxKind::ElementAccessExpression)
        || (nodes::is_postfix_unary_expression(last.kind())
          && PostfixUnaryExpressionSyntax(last).operand().kind()
            == SyntaxKind::InvocationExpression))
    }) || {
      // A last group of just a `!` stays on the line.
      let last = group(groups.len() - 1);
      last.len() == 1 && nodes::is_postfix_unary_expression(last[0].node.kind())
    }))
    || has_parent(node, |kind| kind == SyntaxKind::InterpolatedStringExpression)
    // A multiline string in a chain: conditional groups don't propagate breaks.
    || group(0).iter().any(|it| {
      let kind = it.node.kind();
      if nodes::is_literal_expression(kind) {
        let token = LiteralExpressionSyntax(it.node).token();
        token.kind() == SyntaxKind::MultiLineRawStringLiteralToken || token.text().contains('\n')
      } else {
        kind == SyntaxKind::InterpolatedStringExpression
          && InterpolatedStringExpressionSyntax(it.node).string_start_token().kind()
            == SyntaxKind::InterpolatedMultiLineRawStringStartToken
      }
    });

  if force_one_line {
    return d.group(d.concat_iter(one_line()));
  }

  let docs_of = |range: &[PrintedNode<'a>]| d.concat_iter(range.iter().map(|it| it.doc));
  let expanded = d.concat([
    docs_of(group(0)),
    if should_merge_first_two_groups {
      let last = group(1).last().map(|it| it.doc);
      let ends_with_indent = matches!(
        last,
        Some(Doc::Group(group)) if matches!(group.contents.get(), Doc::Indent(_))
      );
      d.indent_if(groups.len() > 2 && !ends_with_indent, docs_of(group(1)))
    } else {
      Doc::Null
    },
    print_indented_group(
      printed,
      &groups[if should_merge_first_two_groups { 2 } else { 1 }.min(groups.len())..],
      c,
    ),
  ]);

  let first = group(0);
  let expanded_only = one_line().skip(1).any(contains_break)
    || first.iter().any(|it| match it.node.kind() {
      SyntaxKind::ArrayCreationExpression => true,
      SyntaxKind::ObjectCreationExpression => {
        ObjectCreationExpressionSyntax(it.node).initializer().is_some()
      }
      _ => false,
    })
    || (first[0].node.kind() == SyntaxKind::ParenthesizedExpression
      && matches!(
        ParenthesizedExpressionSyntax(first[0].node).expression().kind(),
        SyntaxKind::SwitchExpression | SyntaxKind::QueryExpression
      ))
    || parenthesized_expression_contains_break(first[0])
    || parent.is_some_and(|it| {
      it.kind() == SyntaxKind::ExpressionStatement
        && ExpressionStatementSyntax(it).semicolon_token().leading_trivia().any_comment()
    })
    || groups.len() == 1;
  if expanded_only { expanded } else { d.conditional_group([d.concat_iter(one_line()), expanded]) }
}

fn parenthesized_expression_contains_break(printed_node: PrintedNode<'_>) -> bool {
  if printed_node.node.kind() != SyntaxKind::ParenthesizedExpression {
    return false;
  }
  let Doc::Group(group) = printed_node.doc else { return false };
  let Doc::Concat(concat) = group.contents.get() else { return false };
  concat.items().iter().any(|it| matches!(it.get(), Doc::Indent(_)) && contains_break(it.get()))
}

/// The tree has chains from right to left, `((a.b)()).c`; this lists them from left to right.
fn flatten_and_print_nodes<'a>(
  expression: Node<'a>,
  printed_nodes: &mut SmallVec<[PrintedNode<'a>; 16]>,
  c: &mut Context<'a>,
) {
  let kind = expression.kind();
  match kind {
    SyntaxKind::InvocationExpression => {
      let invocation = InvocationExpressionSyntax(expression);
      flatten_and_print_nodes(invocation.expression(), printed_nodes, c);
      let doc = argument_list::print(invocation.argument_list(), c);
      printed_nodes.push(PrintedNode { node: expression, doc });
    }
    SyntaxKind::ElementAccessExpression => {
      let element_access = ElementAccessExpressionSyntax(expression);
      flatten_and_print_nodes(element_access.expression(), printed_nodes, c);
      let doc = node::print(element_access.argument_list().0, c);
      printed_nodes.push(PrintedNode { node: expression, doc });
    }
    _ if nodes::is_member_access_expression(kind) => {
      let member_access = MemberAccessExpressionSyntax(expression);
      flatten_and_print_nodes(member_access.expression(), printed_nodes, c);
      let operator = token::print(member_access.operator_token(), c);
      let name = node::print(member_access.name().0, c);
      printed_nodes.push(PrintedNode { node: expression, doc: c.d.concat([operator, name]) });
    }
    SyntaxKind::ConditionalAccessExpression => {
      let conditional_access = ConditionalAccessExpressionSyntax(expression);
      flatten_and_print_nodes(conditional_access.expression(), printed_nodes, c);
      let doc = token::print(conditional_access.operator_token(), c);
      printed_nodes.push(PrintedNode { node: expression, doc });
      flatten_and_print_nodes(conditional_access.when_not_null(), printed_nodes, c);
    }
    _ if nodes::is_postfix_unary_expression(kind)
      && matches!(
        PostfixUnaryExpressionSyntax(expression).operand().kind(),
        SyntaxKind::InvocationExpression
          | SyntaxKind::SimpleMemberAccessExpression
          | SyntaxKind::PointerMemberAccessExpression
          | SyntaxKind::ParenthesizedExpression
      ) =>
    {
      let postfix = PostfixUnaryExpressionSyntax(expression);
      flatten_and_print_nodes(postfix.operand(), printed_nodes, c);
      let doc = token::print(postfix.operator_token(), c);
      printed_nodes.push(PrintedNode { node: expression, doc });
    }
    _ => {
      let doc = node::print(expression, c);
      printed_nodes.push(PrintedNode { node: expression, doc });
    }
  }
}

/// Groups `a?.b.c!.d` to print it as `a`, `?.b`, `.c!` and `.d` on lines of their own.
fn group_printed_nodes_on_lines(printed_nodes: &[PrintedNode<'_>]) -> Groups {
  let mut groups = Groups::new();
  let mut start = 0;
  for index in 1..printed_nodes.len() {
    let kind = printed_nodes[index].node.kind();
    let new_group = kind == SyntaxKind::ConditionalAccessExpression
      || ((nodes::is_member_access_expression(kind)
        || matches!(kind, SyntaxKind::MemberBindingExpression | SyntaxKind::IdentifierName))
        && printed_nodes[index - 1].node.kind() != SyntaxKind::ConditionalAccessExpression);
    if new_group {
      groups.push(start..index);
      start = index;
    }
  }
  groups.push(start..printed_nodes.len());
  groups
}

/// Groups `a().b.c().d().e` as `[a, ()]`, `[.b, .c, ()]`, `[.d, ()]`, `[.e]`, to print it as `a()`, `.b.c()`,
/// `.d()` and `.e` on lines of their own.
fn group_printed_nodes_prettier_style(printed_nodes: &[PrintedNode<'_>]) -> Groups {
  let count = printed_nodes.len();
  let kind = |index: usize| printed_nodes[index].node.kind();
  let mut groups = Groups::new();
  let mut index = 1;
  while index < count && kind(index) == SyntaxKind::InvocationExpression {
    index += 1;
  }
  if !(kind(0) == SyntaxKind::InvocationExpression || nodes::is_postfix_unary_expression(kind(0)))
    && index < count
    && (kind(index) == SyntaxKind::ElementAccessExpression
      || nodes::is_postfix_unary_expression(kind(index)))
  {
    index += 1;
  }
  groups.push(0..index);

  let mut start = index;
  let mut has_seen_node_that_requires_break = false;
  while index < count {
    let kind = kind(index);
    if has_seen_node_that_requires_break
      && (nodes::is_member_access_expression(kind)
        || kind == SyntaxKind::ConditionalAccessExpression)
    {
      groups.push(start..index);
      start = index;
      has_seen_node_that_requires_break = false;
    }
    if matches!(kind, SyntaxKind::InvocationExpression | SyntaxKind::ElementAccessExpression) {
      has_seen_node_that_requires_break = true;
    }
    index += 1;
  }
  if start < count {
    groups.push(start..count);
  }
  groups
}

fn print_indented_group<'a>(
  printed_nodes: &[PrintedNode<'a>],
  groups: &[Range<usize>],
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  if groups.is_empty() {
    return Doc::Null;
  }
  let docs_of =
    |range: &Range<usize>| d.concat_iter(printed_nodes[range.clone()].iter().map(|it| it.doc));
  let mut result = d.vec(groups.len() * 2);
  let mut index = 0;
  while index < groups.len() {
    let possible_contents = get_possible_contents(printed_nodes, groups, &mut index, c);
    if !possible_contents.is_null() {
      index -= 1;
      result.push(possible_contents);
    } else {
      result.push(Doc::HARD_LINE);
      result.push(d.group(docs_of(&groups[index])));
    }
    index += 1;
  }
  d.indent(d.group_vec(result))
}

/// `GetPossibleContents`: `ThenInclude` calls, indented under the call before them.
fn get_possible_contents<'a>(
  printed_nodes: &[PrintedNode<'a>],
  groups: &[Range<usize>],
  index: &mut usize,
  c: &mut Context<'a>,
) -> Doc<'a> {
  let d = c.d;
  if *index >= groups.len() {
    return Doc::Null;
  }
  let next_group = &printed_nodes[groups[*index].clone()];
  let first = next_group[0].node;
  let is_then_include = nodes::is_member_access_expression(first.kind()) && {
    let name = MemberAccessExpressionSyntax(first).name();
    name.kind() == SyntaxKind::IdentifierName && name.identifier().text() == "ThenInclude"
  };
  if !is_then_include {
    return Doc::Null;
  }
  *index += 1;
  let group = d.group(d.concat_iter(next_group.iter().map(|it| it.doc)));
  let rest = get_possible_contents(printed_nodes, groups, index, c);
  d.indent_of([Doc::HARD_LINE, group, rest])
}

/// Merging the first two groups looks better in some cases: `this.CallMethod()` on the first line, not `this`.
fn should_merge_first_two_groups(
  printed_nodes: &[PrintedNode<'_>],
  groups: &Groups,
  parent: Option<Node<'_>>,
) -> bool {
  if groups.len() < 2 || groups[0].len() != 1 {
    return false;
  }
  let first_node = printed_nodes[groups[0].start].node;
  let short_first = match first_node.kind() {
    SyntaxKind::IdentifierName => {
      utf16_len(IdentifierNameSyntax(first_node).identifier().text()) <= 4
    }
    SyntaxKind::ThisExpression | SyntaxKind::PredefinedType | SyntaxKind::BaseExpression => true,
    _ => false,
  };
  if !short_first {
    return false;
  }
  groups[1].len() == 1
    || parent.is_some_and(|it| {
      matches!(
        it.kind(),
        SyntaxKind::SimpleLambdaExpression | SyntaxKind::Argument | SyntaxKind::ExpressionStatement
      ) || nodes::is_binary_expression(it.kind())
    })
    || {
      let second = printed_nodes[groups[1].start + 1].node.kind();
      matches!(second, SyntaxKind::InvocationExpression | SyntaxKind::ElementAccessExpression)
        || nodes::is_postfix_unary_expression(second)
    }
}
