//! `ConstraintClauses`: the `where` clauses of a declaration.

use super::prelude::*;

pub(crate) fn print<'a>(
  constraint_clauses: SyntaxList<'a, TypeParameterConstraintClauseSyntax<'a>>,
  c: &mut Context<'a>,
) {
  if constraint_clauses.is_empty() {
    return c.null();
  }
  c.group(|c| {
    c.indent(|c| {
      c.hard_line();
      c.concat(|c| {
        for (index, clause) in constraint_clauses.iter().enumerate() {
          if index != 0 {
            c.hard_line();
          }
          type_parameter_constraint_clause::print(clause, c);
        }
      });
    })
  })
}
