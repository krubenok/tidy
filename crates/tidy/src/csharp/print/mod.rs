//! CSharpier's printer: its `SyntaxPrinter`, from Roslyn's syntax nodes to docs.

use super::doc::PrintOptions;
use super::syntax::Tree;
use crate::Error;

/// Prints `tree` into `output`.
pub(crate) fn print(
  tree: &Tree,
  options: &PrintOptions<'_>,
  output: &mut String,
) -> Result<(), Error> {
  let _ = (tree, options, output);
  Err(Error::Syntax { message: "the C# printer is not written yet".into(), at: 0 })
}

/// The doc of `tree`, as CSharpier's `DocSerializer` writes it.
#[cfg(tidy_bench)]
pub(crate) fn serialize(tree: &Tree) -> String {
  let _ = tree;
  String::new()
}
