//! Roslyn's C# syntax tree: its kinds, its nodes and their fields, as flat arrays.

mod dump;
mod kind;
pub mod nodes;
mod tree;

pub use kind::SyntaxKind;
pub use nodes::*;
pub use tree::{
  Child, Node, SeparatedList, SyntaxList, Token, TokenList, Tree, Trivia, TriviaList, Typed, flags,
};
pub(crate) use tree::{Elem, NONE, NodeData, TriviaData, token_flags};
