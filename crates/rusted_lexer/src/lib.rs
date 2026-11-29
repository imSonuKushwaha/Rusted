//! Lexer for the Rusted JavaScript engine.
//!
//! Turns ES5 source text into a stream of [`Token`]s. Each token carries a
//! byte [`Span`] into the source; use [`LineIndex`] to turn spans into
//! human-readable line and column numbers.
//!
//! ```
//! use rusted_lexer::{tokenize, TokenKind, Keyword};
//!
//! let tokens = tokenize("var x = 1;").unwrap();
//! assert_eq!(tokens[0].kind, TokenKind::Keyword(Keyword::Var));
//! ```
//!
//! Regular expression literals are not produced by this lexer: `/` is always
//! lexed as a division operator. Telling the two apart needs grammar context,
//! so the parser is responsible for re-scanning a regex when it expects one.

#![forbid(unsafe_code)]

mod error;
mod lexer;
mod line_index;
mod span;
mod token;

pub use error::{LexError, LexErrorKind};
pub use lexer::{Lexer, tokenize};
pub use line_index::{LineCol, LineIndex};
pub use span::Span;
pub use token::{Keyword, Punct, Token, TokenKind};
