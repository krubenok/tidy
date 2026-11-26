//! A C# parser that builds the tree Roslyn 5.12.0 builds, for code that Roslyn parses without errors.

use super::syntax::Tree;
use crate::Error;

/// Parses `text`, without a byte order mark, into `tree`, with the preprocessor symbols `symbols` defined. Fails
/// where Roslyn reports an error, but for `#error` directives.
pub(crate) fn parse(text: &str, symbols: &[&str], tree: &mut Tree) -> Result<(), Error> {
  let _ = (text, symbols, tree);
  Err(Error::Syntax { message: "the C# parser is not written yet".into(), at: 0 })
}
