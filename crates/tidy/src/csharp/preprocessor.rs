//! CSharpier's preprocessor symbol sets (`PreprocessorSymbols` and `BooleanExpressionParser`): the sets of symbols
//! that turn on each branch of the `#if` directives of a text, so that the code in each branch is formatted too.

use super::syntax::{SyntaxKind, Tree};

/// The sets of symbols to parse the text of `tree` with, after it has been formatted without any: CSharpier's
/// `PreprocessorSymbols.GetSets`.
pub(crate) fn sets(tree: &Tree) -> Vec<Vec<String>> {
  let root = tree.root();
  let mut walker =
    Walker { sets: Vec::new(), squashed: Vec::new(), contexts: vec![Vec::new(), Vec::new()] };
  if !root.contains_directives() {
    return walker.sets;
  }
  for token in root.tokens() {
    for trivia in token.leading_trivia().iter() {
      let Some(structure) = trivia.structure() else { continue };
      match trivia.kind() {
        SyntaxKind::IfDirectiveTrivia => {
          walker.contexts.push(Vec::new());
          walker.parse(condition(structure));
        }
        SyntaxKind::ElifDirectiveTrivia => walker.parse(condition(structure)),
        SyntaxKind::ElseDirectiveTrivia => walker.visit_else(),
        SyntaxKind::EndIfDirectiveTrivia => walker.visit_end_if(),
        _ => {}
      }
    }
  }
  walker.sets
}

/// The text of the condition of an `#if` or `#elif`, with its trivia: `Condition.ToFullString()`.
fn condition(directive: super::syntax::Node<'_>) -> String {
  directive.node_at(2).map(|it| it.full_text().to_owned()).unwrap_or_default()
}

struct Walker {
  sets: Vec<Vec<String>>,
  squashed: Vec<String>,
  /// The boolean expressions of each `#if` that is open, innermost last, under a context for the root and one for
  /// its parent, as in CSharpier.
  contexts: Vec<Vec<Expression>>,
}

impl Walker {
  fn current(&mut self) -> &mut Vec<Expression> {
    self.contexts.last_mut().unwrap()
  }

  fn parse(&mut self, mut expression: String) {
    if let Some(at) = expression.find('/')
      && at > 0
    {
      expression.truncate(at);
    }
    let parsed = Expression::parse(&expression);
    self.current().push(parsed);
  }

  fn visit_else(&mut self) {
    let mut all: Vec<String> = Vec::new();
    for expression in self.current().iter() {
      for name in &expression.parameters {
        if !all.contains(name) {
          all.push(name.clone());
        }
      }
    }
    let combination = combinations(&all)
      .into_iter()
      .find(|combination| self.current().iter().all(|it| !it.evaluate(combination)));
    let Some(combination) = combination else { return };
    let parameters: Vec<String> =
      combination.iter().filter(|(_, value)| *value).map(|(name, _)| name.clone()).collect();
    // `o => o.All(p => p.Value)`: every symbol set.
    let postfix = parameters.iter().map(|name| Item::Variable(name.clone())).collect();
    self.current().push(Expression { parameters, postfix, all: true });
  }

  fn visit_end_if(&mut self) {
    let parent = &self.contexts[self.contexts.len() - 2];
    let parent_symbols = parent.last().map(symbols).unwrap_or_default();
    let current = self.contexts.pop().unwrap();
    for expression in &current {
      let mut set = symbols(expression);
      for symbol in &parent_symbols {
        if !set.contains(symbol) {
          set.push(symbol.clone());
        }
      }
      if set.is_empty() {
        continue;
      }
      let squashed = set.join(",");
      if !self.squashed.contains(&squashed) {
        self.sets.push(set);
        self.squashed.push(squashed);
      }
    }
    if self.contexts.len() < 2 {
      // CSharpier's root context has a parent with no expressions; an `#endif` without an `#if` leaves it there.
      self.contexts.insert(0, Vec::new());
    }
  }
}

/// The symbols that make `expression` true, sorted, or none.
fn symbols(expression: &Expression) -> Vec<String> {
  match combinations(&expression.parameters).into_iter().find(|it| expression.evaluate(it)) {
    Some(combination) => {
      let mut names: Vec<String> =
        combination.into_iter().filter(|(_, value)| *value).map(|(name, _)| name).collect();
      names.sort();
      names
    }
    None => Vec::new(),
  }
}

/// Every assignment of `names` to true and false, in CSharpier's order.
fn combinations(names: &[String]) -> Vec<Vec<(String, bool)>> {
  let Some((first, rest)) = names.split_first() else { return vec![Vec::new()] };
  let mut out = Vec::new();
  for sub in combinations(rest) {
    for value in [false, true] {
      let mut combination = sub.clone();
      combination.push((first.clone(), value));
      out.push(combination);
    }
  }
  out
}

#[derive(Clone, Debug)]
enum Item {
  Variable(String),
  True,
  False,
  And,
  Or,
  Not,
  Equals,
  NotEquals,
  LeftParen,
  RightParen,
}

/// `BooleanExpression`: its symbols in the order they first appear, and the expression in postfix.
#[derive(Clone, Debug)]
struct Expression {
  parameters: Vec<String>,
  postfix: Vec<Item>,
  /// Made by an `#else`: true if all its symbols are.
  all: bool,
}

impl Expression {
  /// `BooleanExpressionParser.Parse`: every operator has the same precedence, as in CSharpier.
  fn parse(input: &str) -> Expression {
    let is_value = |char: char| char.is_alphanumeric() || char == '_';
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut x = 0;
    while x < chars.len() {
      let char = chars[x];
      if super::doc::is_dotnet_whitespace(char) {
        x += 1;
        continue;
      }
      if is_value(char) {
        let start = x;
        while x < chars.len() && is_value(chars[x]) {
          x += 1;
        }
        let value: String = chars[start..x].iter().collect();
        tokens.push(match value.as_str() {
          "true" => Item::True,
          "false" => Item::False,
          _ => Item::Variable(value),
        });
        continue;
      }
      match char {
        '(' => tokens.push(Item::LeftParen),
        ')' => tokens.push(Item::RightParen),
        '&' => {
          x += 1;
          tokens.push(Item::And);
        }
        '|' => {
          x += 1;
          tokens.push(Item::Or);
        }
        '=' => {
          x += 1;
          tokens.push(Item::Equals);
        }
        '!' if chars.get(x + 1) == Some(&'=') => {
          x += 1;
          tokens.push(Item::NotEquals);
        }
        '!' => tokens.push(Item::Not),
        _ => {}
      }
      x += 1;
    }

    let mut postfix = Vec::new();
    let mut operators: Vec<Item> = Vec::new();
    for token in tokens {
      match token {
        Item::Variable(_) | Item::True | Item::False => postfix.push(token),
        Item::And | Item::Or | Item::Equals | Item::NotEquals => {
          while operators.last().is_some_and(|it| !matches!(it, Item::LeftParen)) {
            postfix.push(operators.pop().unwrap());
          }
          operators.push(token);
        }
        Item::Not | Item::LeftParen => operators.push(token),
        Item::RightParen => {
          while operators.last().is_some_and(|it| !matches!(it, Item::LeftParen)) {
            postfix.push(operators.pop().unwrap());
          }
          operators.pop();
        }
      }
    }
    while let Some(operator) = operators.pop() {
      postfix.push(operator);
    }

    let mut parameters: Vec<String> = Vec::new();
    for item in &postfix {
      if let Item::Variable(name) = item
        && !parameters.contains(name)
      {
        parameters.push(name.clone());
      }
    }
    Expression { parameters, postfix, all: false }
  }

  fn evaluate(&self, values: &[(String, bool)]) -> bool {
    let value =
      |name: &str| values.iter().find(|(it, _)| it == name).is_some_and(|(_, value)| *value);
    if self.all {
      return self.parameters.iter().all(|name| value(name));
    }
    let mut stack: Vec<bool> = Vec::new();
    for item in &self.postfix {
      let result = match item {
        Item::Variable(name) => value(name),
        Item::True => true,
        Item::False => false,
        Item::Not => !stack.pop().unwrap_or(false),
        Item::And | Item::Or | Item::Equals | Item::NotEquals => {
          let right = stack.pop().unwrap_or(false);
          let left = stack.pop().unwrap_or(false);
          match item {
            Item::And => left && right,
            Item::Or => left || right,
            Item::Equals => left == right,
            _ => left != right,
          }
        }
        Item::LeftParen | Item::RightParen => continue,
      };
      stack.push(result);
    }
    stack.pop().unwrap_or(false)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn first_true(input: &str) -> Vec<String> {
    symbols(&Expression::parse(input))
  }

  #[test]
  fn finds_the_symbols_that_make_a_condition_true() {
    assert_eq!(first_true("DEBUG"), ["DEBUG"]);
    assert_eq!(first_true("!DEBUG"), Vec::<String>::new());
    assert_eq!(first_true("A && B"), ["A", "B"]);
    assert_eq!(first_true("A || B"), ["A"]);
    assert_eq!(first_true("(A || B) && !C"), ["A"]);
    assert_eq!(first_true("A == false"), Vec::<String>::new());
  }
}
