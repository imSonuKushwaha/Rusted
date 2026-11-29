use crate::{Keyword, LexError, LexErrorKind, Punct, Span, Token, TokenKind};

/// Lexes a whole source text. On success the last token is always
/// [`TokenKind::Eof`]. Stops at the first error.
pub fn tokenize(source: &str) -> Result<Vec<Token>, LexError> {
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();
    loop {
        let token = lexer.next_token()?;
        let at_end = token.kind == TokenKind::Eof;
        tokens.push(token);
        if at_end {
            return Ok(tokens);
        }
    }
}

/// An on-demand lexer: call [`Lexer::next_token`] repeatedly to pull tokens.
///
/// Once the end of input is reached every further call returns
/// [`TokenKind::Eof`]. After an error the lexer's position is unspecified and
/// it should not be used further.
#[derive(Debug, Clone)]
pub struct Lexer<'src> {
    source: &'src str,
    /// Byte offset of the next unread character.
    pos: usize,
}

impl<'src> Lexer<'src> {
    /// Creates a lexer at the start of `source`.
    ///
    /// Panics if `source` is 4 GiB or larger, because spans use 32-bit offsets.
    pub fn new(source: &'src str) -> Self {
        assert!(
            u32::try_from(source.len()).is_ok(),
            "source text must be smaller than 4 GiB"
        );
        Lexer { source, pos: 0 }
    }

    /// Lexes and returns the next token.
    pub fn next_token(&mut self) -> Result<Token, LexError> {
        let newline_before = self.skip_trivia()?;
        let start = self.pos;

        let Some(c) = self.peek() else {
            return Ok(Token {
                kind: TokenKind::Eof,
                span: span(start, start),
                newline_before,
            });
        };

        let kind = if is_id_start(c) {
            self.identifier_or_keyword()
        } else if c.is_ascii_digit()
            || (c == '.' && self.peek_nth(1).is_some_and(|d| d.is_ascii_digit()))
        {
            self.number()?
        } else if c == '"' || c == '\'' {
            self.string(c)?
        } else if let Some(punct) = self.punct() {
            TokenKind::Punct(punct)
        } else {
            return Err(error(
                LexErrorKind::UnexpectedChar(c),
                start,
                start + c.len_utf8(),
            ));
        };

        Ok(Token {
            kind,
            span: span(start, self.pos),
            newline_before,
        })
    }

    fn peek(&self) -> Option<char> {
        self.source[self.pos..].chars().next()
    }

    fn peek_nth(&self, n: usize) -> Option<char> {
        self.source[self.pos..].chars().nth(n)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    /// Skips whitespace and comments. Returns whether a line terminator was
    /// skipped, including one inside a block comment.
    fn skip_trivia(&mut self) -> Result<bool, LexError> {
        let mut newline = false;
        loop {
            match self.peek() {
                Some(c) if is_line_terminator(c) => {
                    newline = true;
                    self.bump();
                }
                Some(c) if is_whitespace(c) => {
                    self.bump();
                }
                Some('/') => match self.peek_nth(1) {
                    Some('/') => self.skip_line_comment(),
                    Some('*') => newline |= self.skip_block_comment()?,
                    _ => return Ok(newline),
                },
                _ => return Ok(newline),
            }
        }
    }

    /// Skips a `//` comment up to, but not including, the line terminator.
    fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek() {
            if is_line_terminator(c) {
                return;
            }
            self.bump();
        }
    }

    /// Skips a `/* */` comment. Returns whether it contained a line terminator.
    fn skip_block_comment(&mut self) -> Result<bool, LexError> {
        let start = self.pos;
        self.pos += 2;
        let mut newline = false;
        loop {
            match self.bump() {
                None => return Err(error(LexErrorKind::UnterminatedComment, start, start + 2)),
                Some('*') if self.peek() == Some('/') => {
                    self.pos += 1;
                    return Ok(newline);
                }
                Some(c) if is_line_terminator(c) => newline = true,
                Some(_) => {}
            }
        }
    }

    fn identifier_or_keyword(&mut self) -> TokenKind {
        let start = self.pos;
        while self.peek().is_some_and(is_id_part) {
            self.bump();
        }
        let text = &self.source[start..self.pos];
        match text {
            "null" => TokenKind::Null,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            _ => match Keyword::lookup(text) {
                Some(kw) => TokenKind::Keyword(kw),
                None => TokenKind::Identifier(text.to_owned()),
            },
        }
    }

    fn number(&mut self) -> Result<TokenKind, LexError> {
        let start = self.pos;

        if self.peek() == Some('0') {
            match self.peek_nth(1) {
                Some('x' | 'X') => return self.hex_number(start),
                Some(d) if d.is_ascii_digit() => {
                    return Err(error(LexErrorKind::LegacyOctal, start, start + 2));
                }
                _ => {}
            }
        }

        self.eat_decimal_digits();
        if self.peek() == Some('.') {
            self.pos += 1;
            self.eat_decimal_digits();
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.pos += 1;
            }
            if self.eat_decimal_digits() == 0 {
                return Err(error(LexErrorKind::InvalidNumber, start, self.pos));
            }
        }
        self.check_number_end(start)?;

        let text = &self.source[start..self.pos];
        text.parse::<f64>()
            .map(TokenKind::Number)
            .map_err(|_| error(LexErrorKind::InvalidNumber, start, self.pos))
    }

    /// Lexes `0x...`. `start` is the offset of the leading `0`.
    fn hex_number(&mut self, start: usize) -> Result<TokenKind, LexError> {
        self.pos += 2;
        let digits_start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
            self.pos += 1;
        }
        let digits = &self.source[digits_start..self.pos];
        if digits.is_empty() {
            return Err(error(LexErrorKind::InvalidNumber, start, self.pos));
        }
        self.check_number_end(start)?;

        // Up to 32 hex digits fit in u128, whose `as f64` conversion rounds
        // correctly. Longer literals overflow f64 precision anyway.
        let value = match u128::from_str_radix(digits, 16) {
            Ok(n) => n as f64,
            Err(_) => digits
                .chars()
                .filter_map(|c| c.to_digit(16))
                .fold(0.0, |acc, d| acc * 16.0 + f64::from(d)),
        };
        Ok(TokenKind::Number(value))
    }

    /// Consumes ASCII decimal digits and returns how many were consumed.
    fn eat_decimal_digits(&mut self) -> usize {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        self.pos - start
    }

    /// A numeric literal must not be immediately followed by an identifier
    /// character or digit, so `3in` and `1_000` are errors.
    fn check_number_end(&self, start: usize) -> Result<(), LexError> {
        match self.peek() {
            Some(c) if is_id_start(c) || c.is_ascii_digit() => Err(error(
                LexErrorKind::InvalidNumber,
                start,
                self.pos + c.len_utf8(),
            )),
            _ => Ok(()),
        }
    }

    fn string(&mut self, quote: char) -> Result<TokenKind, LexError> {
        let start = self.pos;
        self.bump();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return Err(error(LexErrorKind::UnterminatedString, start, self.pos)),
                Some(c) if c == quote => {
                    self.bump();
                    return Ok(TokenKind::String(value));
                }
                Some(c) if is_line_terminator(c) => {
                    return Err(error(LexErrorKind::UnterminatedString, start, self.pos));
                }
                Some('\\') => self.escape(start, &mut value)?,
                Some(c) => {
                    value.push(c);
                    self.bump();
                }
            }
        }
    }

    /// Decodes one escape sequence starting at a `\` and appends the result to
    /// `out`. `string_start` is the offset of the string's opening quote.
    fn escape(&mut self, string_start: usize, out: &mut String) -> Result<(), LexError> {
        let start = self.pos;
        self.bump();
        let Some(c) = self.bump() else {
            return Err(error(
                LexErrorKind::UnterminatedString,
                string_start,
                self.pos,
            ));
        };
        let decoded = match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'v' => '\u{b}',
            '0' if !self.peek().is_some_and(|d| d.is_ascii_digit()) => '\0',
            '0'..='7' => return Err(error(LexErrorKind::LegacyOctal, start, self.pos)),
            '8' | '9' => return Err(error(LexErrorKind::InvalidEscape, start, self.pos)),
            'x' => {
                let unit = self
                    .hex_digits(2)
                    .ok_or_else(|| error(LexErrorKind::InvalidEscape, start, self.pos))?;
                char::from_u32(unit).expect("two hex digits are always a valid char")
            }
            'u' => self.unicode_escape(start)?,
            '\r' => {
                if self.peek() == Some('\n') {
                    self.bump();
                }
                return Ok(());
            }
            c if is_line_terminator(c) => return Ok(()),
            other => other,
        };
        out.push(decoded);
        Ok(())
    }

    /// Decodes the four hex digits after `\u`, joining a high surrogate with a
    /// directly following `\uDC00`-`\uDFFF` low surrogate. `start` is the
    /// offset of the backslash.
    fn unicode_escape(&mut self, start: usize) -> Result<char, LexError> {
        let unit = self
            .hex_digits(4)
            .ok_or_else(|| error(LexErrorKind::InvalidEscape, start, self.pos))?;

        match unit {
            0xD800..=0xDBFF => {
                let rest = &self.source[self.pos..];
                let low = rest
                    .strip_prefix("\\u")
                    .and_then(|r| r.get(..4))
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .filter(|low| (0xDC00..=0xDFFF).contains(low));
                let Some(low) = low else {
                    return Err(error(LexErrorKind::LoneSurrogate, start, self.pos));
                };
                self.pos += 6;
                let code = 0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00);
                Ok(char::from_u32(code).expect("surrogate pair decodes to a valid char"))
            }
            0xDC00..=0xDFFF => Err(error(LexErrorKind::LoneSurrogate, start, self.pos)),
            _ => Ok(char::from_u32(unit).expect("non-surrogate BMP code point is a valid char")),
        }
    }

    /// Reads exactly `count` hex digits and returns their value, or `None` if
    /// fewer are present.
    fn hex_digits(&mut self, count: usize) -> Option<u32> {
        let mut value = 0;
        for _ in 0..count {
            let digit = self.peek()?.to_digit(16)?;
            self.pos += 1;
            value = value * 16 + digit;
        }
        Some(value)
    }

    fn punct(&mut self) -> Option<Punct> {
        let rest = &self.source[self.pos..];
        let &(text, punct) = Punct::LONGEST_FIRST
            .iter()
            .find(|(text, _)| rest.starts_with(text))?;
        self.pos += text.len();
        Some(punct)
    }
}

fn span(start: usize, end: usize) -> Span {
    Span::new(start as u32, end as u32)
}

fn error(kind: LexErrorKind, start: usize, end: usize) -> LexError {
    LexError {
        kind,
        span: span(start, end),
    }
}

/// ECMAScript line terminators: LF, CR, LINE SEPARATOR, PARAGRAPH SEPARATOR.
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// ECMAScript whitespace: TAB, VT, FF, SPACE, NBSP, BOM and other Unicode
/// space separators (category Zs). Excludes line terminators and U+0085.
fn is_whitespace(c: char) -> bool {
    match c {
        '\t' | '\u{b}' | '\u{c}' | ' ' | '\u{a0}' | '\u{feff}' => true,
        c if c.is_ascii() || c == '\u{85}' || is_line_terminator(c) => false,
        c => c.is_whitespace(),
    }
}

/// Characters that may start an identifier: `$`, `_` and Unicode letters.
/// Unicode escapes (`a`) in identifiers are not supported.
fn is_id_start(c: char) -> bool {
    c == '$' || c == '_' || c.is_alphabetic()
}

/// Characters that may continue an identifier: identifier starts, Unicode
/// letters and digits, ZWNJ and ZWJ.
fn is_id_part(c: char) -> bool {
    is_id_start(c) || c.is_alphanumeric() || c == '\u{200c}' || c == '\u{200d}'
}

#[cfg(test)]
mod tests {
    use super::*;
    use LexErrorKind as E;
    use Punct as P;
    use TokenKind as T;

    /// Token kinds of `src`, without the trailing `Eof`.
    fn kinds(src: &str) -> Vec<TokenKind> {
        let mut tokens = tokenize(src).unwrap_or_else(|e| panic!("{src:?}: {e:?}"));
        assert_eq!(tokens.pop().map(|t| t.kind), Some(T::Eof));
        tokens.into_iter().map(|t| t.kind).collect()
    }

    fn single(src: &str) -> TokenKind {
        let mut k = kinds(src);
        assert_eq!(k.len(), 1, "{src:?} gave {k:?}");
        k.remove(0)
    }

    fn err(src: &str) -> LexError {
        match tokenize(src) {
            Ok(tokens) => panic!("{src:?} lexed without error: {tokens:?}"),
            Err(e) => e,
        }
    }

    fn ident(name: &str) -> TokenKind {
        T::Identifier(name.to_owned())
    }

    fn num(n: f64) -> TokenKind {
        T::Number(n)
    }

    fn string(s: &str) -> TokenKind {
        T::String(s.to_owned())
    }

    #[test]
    fn empty_source_is_just_eof() {
        let tokens = tokenize("").unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, T::Eof);
        assert_eq!(tokens[0].span, Span::new(0, 0));
    }

    #[test]
    fn eof_repeats_after_end() {
        let mut lexer = Lexer::new("x");
        lexer.next_token().unwrap();
        assert_eq!(lexer.next_token().unwrap().kind, T::Eof);
        assert_eq!(lexer.next_token().unwrap().kind, T::Eof);
    }

    #[test]
    fn var_declaration() {
        assert_eq!(
            kinds("var answer = 42;"),
            vec![
                T::Keyword(Keyword::Var),
                ident("answer"),
                T::Punct(P::Assign),
                num(42.0),
                T::Punct(P::Semicolon),
            ]
        );
    }

    #[test]
    fn keywords_literals_and_identifiers() {
        assert_eq!(single("function"), T::Keyword(Keyword::Function));
        assert_eq!(single("typeof"), T::Keyword(Keyword::Typeof));
        assert_eq!(single("null"), T::Null);
        assert_eq!(single("true"), T::True);
        assert_eq!(single("false"), T::False);
        assert_eq!(single("functions"), ident("functions"));
        assert_eq!(single("let"), ident("let"));
        assert_eq!(single("class"), ident("class"));
        assert_eq!(single("Null"), ident("Null"));
    }

    #[test]
    fn identifier_characters() {
        assert_eq!(single("$"), ident("$"));
        assert_eq!(single("_x1"), ident("_x1"));
        assert_eq!(single("$el_2"), ident("$el_2"));
        assert_eq!(single("café"), ident("café"));
        assert_eq!(single("переменная"), ident("переменная"));
        assert_eq!(single("名前"), ident("名前"));
    }

    #[test]
    fn decimal_numbers() {
        assert_eq!(single("0"), num(0.0));
        assert_eq!(single("42"), num(42.0));
        assert_eq!(single("2.75"), num(2.75));
        assert_eq!(single(".5"), num(0.5));
        assert_eq!(single("1."), num(1.0));
        assert_eq!(single("0.5"), num(0.5));
        assert_eq!(single("1e3"), num(1000.0));
        assert_eq!(single("1.5E-2"), num(0.015));
        assert_eq!(single("2e+2"), num(200.0));
        assert_eq!(single("1.e2"), num(100.0));
        assert_eq!(single("9007199254740993"), num(9007199254740992.0));
        assert_eq!(single("1e400"), num(f64::INFINITY));
    }

    #[test]
    fn hex_numbers() {
        assert_eq!(single("0xff"), num(255.0));
        assert_eq!(single("0XFF"), num(255.0));
        assert_eq!(single("0x0"), num(0.0));
        assert_eq!(single("0x20000000000001"), num(9007199254740992.0));
        assert_eq!(
            single("0x1ffffffffffffffffffffffffffffffff"),
            num(2f64.powi(129))
        );
    }

    #[test]
    fn member_access_on_number() {
        assert_eq!(
            kinds("1..toString"),
            vec![num(1.0), T::Punct(P::Dot), ident("toString")]
        );
    }

    #[test]
    fn invalid_numbers() {
        assert_eq!(err("0x").kind, E::InvalidNumber);
        assert_eq!(err("0xg").kind, E::InvalidNumber);
        assert_eq!(err("1e").kind, E::InvalidNumber);
        assert_eq!(err("1e+").kind, E::InvalidNumber);
        assert_eq!(err("3in x").kind, E::InvalidNumber);
        assert_eq!(err("1_000").kind, E::InvalidNumber);
        assert_eq!(err("12a").span, Span::new(0, 3));
        assert_eq!(err("08").kind, E::LegacyOctal);
        assert_eq!(err("010").kind, E::LegacyOctal);
    }

    #[test]
    fn strings_with_both_quotes() {
        assert_eq!(single(r#""hello""#), string("hello"));
        assert_eq!(single("'hello'"), string("hello"));
        assert_eq!(single(r#""it's""#), string("it's"));
        assert_eq!(single(r#"'say "hi"'"#), string("say \"hi\""));
        assert_eq!(single("''"), string(""));
        assert_eq!(single("'naïve 名前'"), string("naïve 名前"));
    }

    #[test]
    fn string_escapes() {
        assert_eq!(single(r"'\n\t\r\b\f\v'"), string("\n\t\r\u{8}\u{c}\u{b}"));
        assert_eq!(single(r#"'\'\"\\'"#), string("'\"\\"));
        assert_eq!(single(r"'\0'"), string("\0"));
        assert_eq!(single(r"'\x41\x7a'"), string("Az"));
        let b = '\\';
        assert_eq!(single(&format!("'{b}u0041{b}u00e9'")), string("Aé"));
        assert_eq!(single(&format!("'{b}uD83D{b}uDE00'")), string("😀"));
        assert_eq!(single(r"'\q\$'"), string("q$"));
    }

    #[test]
    fn string_line_continuation() {
        assert_eq!(single("'a\\\nb'"), string("ab"));
        assert_eq!(single("'a\\\r\nb'"), string("ab"));
        assert_eq!(single("'a\\\u{2028}b'"), string("ab"));
    }

    #[test]
    fn string_errors() {
        assert_eq!(err("'abc").kind, E::UnterminatedString);
        assert_eq!(err("'abc").span, Span::new(0, 4));
        assert_eq!(err("'ab\ncd'").kind, E::UnterminatedString);
        assert_eq!(err("'abc\\").kind, E::UnterminatedString);
        assert_eq!(err(r"'\x4'").kind, E::InvalidEscape);
        assert_eq!(err(r"'\u12'").kind, E::InvalidEscape);
        assert_eq!(err(r"'\8'").kind, E::InvalidEscape);
        assert_eq!(err(r"'\1'").kind, E::LegacyOctal);
        assert_eq!(err(r"'\01'").kind, E::LegacyOctal);
        assert_eq!(err(r"'\uD83D'").kind, E::LoneSurrogate);
        assert_eq!(err(r"'\uD83Dx'").kind, E::LoneSurrogate);
        assert_eq!(err(r"'\uDE00'").kind, E::LoneSurrogate);
    }

    #[test]
    fn punctuators_use_longest_match() {
        assert_eq!(
            kinds("a >>>= b"),
            vec![ident("a"), T::Punct(P::UShrAssign), ident("b")]
        );
        assert_eq!(
            kinds("a+++b"),
            vec![ident("a"), T::Punct(P::Inc), T::Punct(P::Plus), ident("b")]
        );
        assert_eq!(
            kinds("a === b !== c"),
            vec![
                ident("a"),
                T::Punct(P::StrictEq),
                ident("b"),
                T::Punct(P::StrictNotEq),
                ident("c"),
            ]
        );
        assert_eq!(
            kinds("x=-1"),
            vec![
                ident("x"),
                T::Punct(P::Assign),
                T::Punct(P::Minus),
                num(1.0)
            ]
        );
    }

    #[test]
    fn every_punctuator_lexes_alone() {
        for &(text, punct) in Punct::LONGEST_FIRST {
            assert_eq!(single(text), T::Punct(punct), "{text}");
        }
    }

    #[test]
    fn slash_is_division() {
        assert_eq!(
            kinds("a / b /= c"),
            vec![
                ident("a"),
                T::Punct(P::Slash),
                ident("b"),
                T::Punct(P::SlashAssign),
                ident("c"),
            ]
        );
    }

    #[test]
    fn comments_are_skipped() {
        assert_eq!(kinds("// only a comment"), vec![]);
        assert_eq!(kinds("/* block */"), vec![]);
        assert_eq!(
            kinds("a /* x */ b // y\nc"),
            vec![ident("a"), ident("b"), ident("c")]
        );
        assert_eq!(kinds("/**/a"), vec![ident("a")]);
        assert_eq!(kinds("/* ** / */a"), vec![ident("a")]);
    }

    #[test]
    fn unterminated_block_comment() {
        let e = err("a /* never closed");
        assert_eq!(e.kind, E::UnterminatedComment);
        assert_eq!(e.span, Span::new(2, 4));
    }

    #[test]
    fn newline_before_flag() {
        let flags = |src: &str| -> Vec<bool> {
            tokenize(src)
                .unwrap()
                .iter()
                .map(|t| t.newline_before)
                .collect()
        };
        assert_eq!(flags("a b"), vec![false, false, false]);
        assert_eq!(flags("a\nb"), vec![false, true, false]);
        assert_eq!(flags("a\r\nb"), vec![false, true, false]);
        assert_eq!(flags("a\u{2029}b"), vec![false, true, false]);
        assert_eq!(flags("a // c\nb"), vec![false, true, false]);
        assert_eq!(flags("a /* c */ b"), vec![false, false, false]);
        assert_eq!(flags("a /* \n */ b"), vec![false, true, false]);
        assert_eq!(flags("\nx"), vec![true, false]);
        assert_eq!(flags("x\n"), vec![false, true]);
    }

    #[test]
    fn unicode_whitespace_is_skipped() {
        assert_eq!(
            kinds("\u{feff}a\u{a0}b\u{3000}c\u{2003}d\u{b}\u{c}e"),
            vec![ident("a"), ident("b"), ident("c"), ident("d"), ident("e")]
        );
    }

    #[test]
    fn next_line_char_is_not_whitespace() {
        assert_eq!(err("a\u{85}b").kind, E::UnexpectedChar('\u{85}'));
    }

    #[test]
    fn unexpected_characters() {
        let e = err("a # b");
        assert_eq!(e.kind, E::UnexpectedChar('#'));
        assert_eq!(e.span, Span::new(2, 3));
        assert_eq!(err("@").kind, E::UnexpectedChar('@'));
        assert_eq!(err("`").kind, E::UnexpectedChar('`'));
        let escaped_identifier = format!("{}u0061", '\\');
        assert_eq!(err(&escaped_identifier).kind, E::UnexpectedChar('\\'));
        assert_eq!(err("é€").span, Span::new(2, 5));
    }

    #[test]
    fn spans_are_byte_ranges() {
        let src = "café = 'é';";
        let tokens = tokenize(src).unwrap();
        let texts: Vec<&str> = tokens.iter().map(|t| t.span.text(src)).collect();
        assert_eq!(texts, vec!["café", "=", "'é'", ";", ""]);
        assert_eq!(
            tokens.last().unwrap().span,
            Span::new(src.len() as u32, src.len() as u32)
        );
    }

    #[test]
    fn small_program() {
        let src = "function add(a, b) {\n  return a + b;\n}\nadd(1, 2);";
        let k = kinds(src);
        assert_eq!(k.len(), 21);
        assert_eq!(k[0], T::Keyword(Keyword::Function));
        assert_eq!(k[1], ident("add"));
        assert_eq!(k[8], T::Keyword(Keyword::Return));
    }
}
