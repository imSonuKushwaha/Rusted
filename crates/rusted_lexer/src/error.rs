use std::fmt;

use crate::Span;

/// A lexing failure and where it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub kind: LexErrorKind,
    /// The source range the error points at.
    pub span: Span,
}

/// What went wrong while lexing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexErrorKind {
    /// A character that cannot start any token.
    UnexpectedChar(char),
    /// A string literal with no closing quote before a line break or end of input.
    UnterminatedString,
    /// A `/* ...` comment with no closing `*/`.
    UnterminatedComment,
    /// A malformed escape sequence inside a string, e.g. `"\x4"`.
    InvalidEscape,
    /// A `\u` escape that names an unpaired UTF-16 surrogate.
    LoneSurrogate,
    /// Legacy octal syntax such as `010` or `"\1"`, which is not supported.
    LegacyOctal,
    /// A malformed number such as `0x`, `1e` or `3in`.
    InvalidNumber,
}

impl fmt::Display for LexErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexErrorKind::UnexpectedChar(c) => write!(f, "unexpected character {c:?}"),
            LexErrorKind::UnterminatedString => f.write_str("unterminated string literal"),
            LexErrorKind::UnterminatedComment => f.write_str("unterminated block comment"),
            LexErrorKind::InvalidEscape => f.write_str("invalid escape sequence"),
            LexErrorKind::LoneSurrogate => {
                f.write_str("unpaired UTF-16 surrogate escape is not supported")
            }
            LexErrorKind::LegacyOctal => f.write_str("legacy octal syntax is not supported"),
            LexErrorKind::InvalidNumber => f.write_str("invalid numeric literal"),
        }
    }
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.kind, f)
    }
}

impl std::error::Error for LexError {}
