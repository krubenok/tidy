//! `ConstraintClauses`: the `where` clauses of a declaration.

use super::prelude::*;

pub(crate) fn print<'a>(
  constraint_clauses: SyntaxList<'a, TypeParameterConstraintClauseSyntax<'a>>,
  c: &mut Context<'a>,
) -> Doc<'a> {
  if constraint_clauses.is_empty() {
    return Doc::Null;
  }
  let d = c.d;
  let mut docs = d.vec(constraint_clauses.len() * 2);
  for (index, clause) in constraint_clauses.iter().enumerate() {
    if index != 0 {
      docs.push(Doc::HARD_LINE);
    }
    docs.push(type_parameter_constraint_clause::print(clause, c));
  }
  let body = d.concat_vec(docs);
  d.group(d.indent_of([Doc::HARD_LINE, body]))
}
