/// A 1-based line and column position. Columns count Unicode scalar values,
/// not bytes, so they match what an editor shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineCol {
    pub line: u32,
    pub col: u32,
}

/// Maps byte offsets in a source text to line and column numbers.
///
/// Built once per source in O(n); each lookup is a binary search over line
/// starts. Recognises the ECMAScript line terminators: `\n`, `\r`, `\r\n`,
/// U+2028 and U+2029.
#[derive(Debug, Clone)]
pub struct LineIndex<'src> {
    source: &'src str,
    line_starts: Vec<u32>,
}

impl<'src> LineIndex<'src> {
    pub fn new(source: &'src str) -> Self {
        let mut line_starts = vec![0];
        let mut chars = source.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            let next_line_start = match c {
                '\r' => match chars.peek() {
                    Some(&(_, '\n')) => {
                        chars.next();
                        i + 2
                    }
                    _ => i + 1,
                },
                '\n' => i + 1,
                '\u{2028}' | '\u{2029}' => i + c.len_utf8(),
                _ => continue,
            };
            line_starts.push(next_line_start as u32);
        }
        LineIndex {
            source,
            line_starts,
        }
    }

    /// Line and column of the byte at `offset`. Offsets past the end clamp
    /// to the end of the source.
    pub fn line_col(&self, offset: u32) -> LineCol {
        let offset = offset.min(self.source.len() as u32);
        let line = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let line_start = self.line_starts[line] as usize;
        let col = self.source[line_start..offset as usize].chars().count();
        LineCol {
            line: line as u32 + 1,
            col: col as u32 + 1,
        }
    }

    /// Text of the 1-based `line`, without its line terminator. Returns an
    /// empty string for lines past the end.
    pub fn line_text(&self, line: u32) -> &'src str {
        let idx = line as usize - 1;
        let Some(&start) = self.line_starts.get(idx) else {
            return "";
        };
        let end = self
            .line_starts
            .get(idx + 1)
            .map_or(self.source.len(), |&s| s as usize);
        self.source[start as usize..end].trim_end_matches(['\n', '\r', '\u{2028}', '\u{2029}'])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_char_is_line_1_col_1() {
        let idx = LineIndex::new("abc");
        assert_eq!(idx.line_col(0), LineCol { line: 1, col: 1 });
    }

    #[test]
    fn counts_all_line_terminators() {
        let src = "a\nb\r\nc\rd\u{2028}e";
        let idx = LineIndex::new(src);
        for (ch, line) in [('a', 1), ('b', 2), ('c', 3), ('d', 4), ('e', 5)] {
            let offset = src.find(ch).unwrap() as u32;
            assert_eq!(idx.line_col(offset), LineCol { line, col: 1 }, "{ch}");
        }
    }

    #[test]
    fn columns_count_chars_not_bytes() {
        let src = "é = 1";
        let idx = LineIndex::new(src);
        let eq = src.find('=').unwrap() as u32;
        assert_eq!(idx.line_col(eq), LineCol { line: 1, col: 3 });
    }

    #[test]
    fn line_text_strips_terminator() {
        let idx = LineIndex::new("one\r\ntwo\n");
        assert_eq!(idx.line_text(1), "one");
        assert_eq!(idx.line_text(2), "two");
        assert_eq!(idx.line_text(3), "");
        assert_eq!(idx.line_text(9), "");
    }
}
