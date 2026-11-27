//! `ConditionalExpression`: `a ? b : c`.

use super::super::prelude::*;

pub(crate) fn print<'a>(node: ConditionalExpressionSyntax<'a>, c: &mut Context<'a>) {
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
) {
  // CSharpier prints both branches before the condition.
  let branch = |branch: Node<'a>, c: &mut Context<'a>| {
    c.piece(|c| {
      if branch.kind() == SyntaxKind::ConditionalExpression {
        print_with_regular_formatting(ConditionalExpressionSyntax(branch), c)
      } else {
        node::print(branch, c)
      }
    })
  };
  let when_true = branch(node.when_true(), c);
  let when_false = branch(node.when_false(), c);
  let parent_is_conditional =
    node.parent().is_some_and(|it| it.kind() == SyntaxKind::ConditionalExpression);
  let condition = node.condition();
  let outer_contents = |c: &mut Context<'a>| {
    c.emit(if parent_is_conditional { Doc::BreakParent } else { Doc::Null });
    if node.parent().is_some_and(|it| it.kind() == SyntaxKind::ReturnStatement)
      && (nodes::is_binary_expression(condition.kind())
        || condition.kind() == SyntaxKind::IsPatternExpression)
    {
      c.indent(|c| {
        c.group(|c| {
          c.if_break(GroupId::NONE, Context::soft_line, Context::null);
          node::print(condition, c);
        })
      });
    } else {
      node::print(condition, c);
    }
    c.indent(|c| {
      c.line();
      // CSharpier prints these tokens before the condition.
      c.check_order();
      token::print_with_suffix(node.question_token(), Doc::Text(" "), c);
      c.emit(when_true);
      c.line();
      token::print_with_suffix(node.colon_token(), Doc::Text(" "), c);
      c.emit(when_false);
    });
  };
  if parent_is_conditional { c.concat(outer_contents) } else { c.group(outer_contents) }
}

/// A chain of conditionals, in the `WhenFalse` of each: like a switch expression.
fn print_with_chained_formatting<'a>(node: ConditionalExpressionSyntax<'a>, c: &mut Context<'a>) {
  let when_true_is_conditional = node.when_true().kind() == SyntaxKind::ConditionalExpression;
  // CSharpier prints both branches before the condition.
  let when_true = c.piece(|c| {
    if when_true_is_conditional {
      print_with_chained_formatting(ConditionalExpressionSyntax(node.when_true()), c)
    } else {
      node::print(node.when_true(), c)
    }
  });
  let when_false = c.piece(|c| match node.when_false() {
    it if it.kind() == SyntaxKind::ConditionalExpression => {
      print_with_chained_formatting(ConditionalExpressionSyntax(it), c)
    }
    it => node::print(it, c),
  });
  let parent = node.parent();
  let indent = parent.is_some_and(|parent| match parent.kind() {
    SyntaxKind::ReturnStatement => true,
    SyntaxKind::Argument => parent.parent().is_some_and(|it| {
      it.kind() == SyntaxKind::ArgumentList && ArgumentListSyntax(it).arguments().len() > 1
    }),
    _ => false,
  });
  c.indent_if(indent, |c| {
    c.group(|c| {
      c.emit(if parent.is_some_and(|it| it.kind() == SyntaxKind::ConditionalExpression) {
        Doc::BreakParent
      } else {
        Doc::Null
      });
      c.group(|c| {
        node::print(node.condition(), c);
        c.indent(|c| {
          c.line();
          token::print_with_suffix(node.question_token(), Doc::Text(" "), c);
          c.indent_if(when_true_is_conditional, |c| c.emit(when_true));
        });
      });
      c.line();
      c.group(|c| {
        token::print_with_suffix(node.colon_token(), Doc::Text(" "), c);
        c.emit(when_false);
      });
    })
  })
}
