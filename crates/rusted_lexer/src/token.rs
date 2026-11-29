use std::fmt;

use crate::Span;

/// One lexical token with its location.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// Whether a line terminator appeared between the previous token and this
    /// one. The parser needs this for automatic semicolon insertion and for
    /// restricted productions such as `return\nvalue`.
    pub newline_before: bool,
}

/// The kind of a token, with its decoded value where it has one.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// An identifier name that is not a keyword, e.g. `foo`, `$el`, `_x`.
    Identifier(String),
    Keyword(Keyword),
    /// `null`
    Null,
    /// `true`
    True,
    /// `false`
    False,
    /// A numeric literal, already converted to its value.
    Number(f64),
    /// A string literal with escapes decoded and quotes removed.
    String(String),
    Punct(Punct),
    /// End of input. Always the last token.
    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Identifier(name) => write!(f, "Identifier {name}"),
            TokenKind::Keyword(kw) => write!(f, "Keyword {}", kw.as_str()),
            TokenKind::Null => f.write_str("Null"),
            TokenKind::True => f.write_str("True"),
            TokenKind::False => f.write_str("False"),
            TokenKind::Number(n) => write!(f, "Number {n}"),
            TokenKind::String(s) => write!(f, "String {s:?}"),
            TokenKind::Punct(p) => write!(f, "Punct {}", p.as_str()),
            TokenKind::Eof => f.write_str("Eof"),
        }
    }
}

macro_rules! keywords {
    ($($variant:ident => $text:literal),* $(,)?) => {
        /// ES5 keywords (ECMA-262 5.1, section 7.6.1.1).
        ///
        /// Future reserved words such as `class` or `let` are lexed as
        /// identifiers; the parser decides when they are not allowed.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Keyword {
            $($variant),*
        }

        impl Keyword {
            /// Looks up a keyword by its exact source spelling.
            pub fn lookup(text: &str) -> Option<Keyword> {
                match text {
                    $($text => Some(Keyword::$variant),)*
                    _ => None,
                }
            }

            /// The keyword's source spelling.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Keyword::$variant => $text),*
                }
            }
        }
    };
}

keywords! {
    Break => "break",
    Case => "case",
    Catch => "catch",
    Continue => "continue",
    Debugger => "debugger",
    Default => "default",
    Delete => "delete",
    Do => "do",
    Else => "else",
    Finally => "finally",
    For => "for",
    Function => "function",
    If => "if",
    In => "in",
    Instanceof => "instanceof",
    New => "new",
    Return => "return",
    Switch => "switch",
    This => "this",
    Throw => "throw",
    Try => "try",
    Typeof => "typeof",
    Var => "var",
    Void => "void",
    While => "while",
    With => "with",
}

macro_rules! punctuators {
    ($($variant:ident => $text:literal),* $(,)?) => {
        /// ES5 punctuators and operators (ECMA-262 5.1, sections 7.7 and 7.8).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Punct {
            $($variant),*
        }

        impl Punct {
            /// Every punctuator, longest spelling first, so that the first
            /// prefix match is the longest match.
            pub(crate) const LONGEST_FIRST: &'static [(&'static str, Punct)] = &[
                $(($text, Punct::$variant)),*
            ];

            /// The punctuator's source spelling.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Punct::$variant => $text),*
                }
            }
        }
    };
}

// Order matters: longer spellings must come before their prefixes.
punctuators! {
    UShrAssign => ">>>=",
    StrictEq => "===",
    StrictNotEq => "!==",
    UShr => ">>>",
    ShlAssign => "<<=",
    ShrAssign => ">>=",
    LtEq => "<=",
    GtEq => ">=",
    Eq => "==",
    NotEq => "!=",
    Inc => "++",
    Dec => "--",
    Shl => "<<",
    Shr => ">>",
    And => "&&",
    Or => "||",
    PlusAssign => "+=",
    MinusAssign => "-=",
    StarAssign => "*=",
    PercentAssign => "%=",
    SlashAssign => "/=",
    AmpAssign => "&=",
    PipeAssign => "|=",
    CaretAssign => "^=",
    LBrace => "{",
    RBrace => "}",
    LParen => "(",
    RParen => ")",
    LBracket => "[",
    RBracket => "]",
    Dot => ".",
    Semicolon => ";",
    Comma => ",",
    Lt => "<",
    Gt => ">",
    Plus => "+",
    Minus => "-",
    Star => "*",
    Slash => "/",
    Percent => "%",
    Amp => "&",
    Pipe => "|",
    Caret => "^",
    Bang => "!",
    Tilde => "~",
    Question => "?",
    Colon => ":",
    Assign => "=",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuators_are_sorted_longest_first() {
        let lens: Vec<usize> = Punct::LONGEST_FIRST.iter().map(|(s, _)| s.len()).collect();
        assert!(lens.windows(2).all(|w| w[0] >= w[1]), "{lens:?}");
    }

    #[test]
    fn keyword_round_trip() {
        assert_eq!(Keyword::lookup("instanceof"), Some(Keyword::Instanceof));
        assert_eq!(Keyword::Instanceof.as_str(), "instanceof");
        assert_eq!(Keyword::lookup("let"), None);
        assert_eq!(Keyword::lookup("Var"), None);
    }
}
