//! Zero-dependency explicit-stack lexer for untyped `ptc-js/v1`.

use crate::ptc::limits::{PTC_MAX_SCRIPT_BYTES, scrubbed_diagnostic};
use serde::{Deserialize, Serialize};
use srx_proto::ptc::{PtcDiagCode, PtcDiagnostic};

/// Exact 1-based UTF-8 source location.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Span {
    pub line: u32,
    pub col: u32,
    pub len: u32,
}

impl Span {
    pub const ZERO: Self = Self {
        line: 1,
        col: 1,
        len: 0,
    };
}

/// Token kinds recognized by the `ptc-js/v1` parser.
#[derive(Clone, Debug, PartialEq)]
pub enum TokKind {
    // Literals
    Number(f64),
    Str(String),
    TemplateNoSub(String),
    TemplateHead(String),
    TemplateMiddle(String),
    TemplateTail(String),
    Ident(String),

    // Supported keywords
    Const,
    Let,
    If,
    Else,
    For,
    Of,
    While,
    Break,
    Continue,
    Return,
    Try,
    Catch,
    Await,
    True,
    False,
    Null,
    Undefined,
    Typeof,
    In,

    // Banned or TypeScript-only keywords (kept explicit for crisp E001 diagnostics)
    BannedKw(String),

    // Punctuators and operators
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Semi,
    Colon,
    Dot,
    QDot,
    Ellipsis,
    Arrow,
    Question,
    Nullish,
    And,
    Or,
    StrictEq,
    StrictNe,
    LooseEq,
    LooseNe,
    Le,
    Ge,
    Lt,
    Gt,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PlusPlus,
    MinusMinus,

    Eof,
}

/// One lexed token with source span and newline-precedence marker for ASI.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokKind,
    pub span: Span,
    pub had_newline_before: bool,
}

fn is_ident_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_' || ch == '$'
}

fn is_ident_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '$'
}

fn classify_word(word: &str) -> TokKind {
    match word {
        "const" => TokKind::Const,
        "let" => TokKind::Let,
        "if" => TokKind::If,
        "else" => TokKind::Else,
        "for" => TokKind::For,
        "of" => TokKind::Of,
        "while" => TokKind::While,
        "break" => TokKind::Break,
        "continue" => TokKind::Continue,
        "return" => TokKind::Return,
        "try" => TokKind::Try,
        "catch" => TokKind::Catch,
        "await" => TokKind::Await,
        "true" => TokKind::True,
        "false" => TokKind::False,
        "null" => TokKind::Null,
        "undefined" => TokKind::Undefined,
        "typeof" => TokKind::Typeof,
        "in" => TokKind::In,
        "var" | "function" | "class" | "this" | "new" | "import" | "export" | "interface"
        | "type" | "as" | "enum" | "namespace" | "implements" | "public" | "private"
        | "protected" | "readonly" | "switch" | "do" | "throw" | "finally" | "yield" | "async"
        | "delete" | "void" | "instanceof" => TokKind::BannedKw(word.to_owned()),
        _ => TokKind::Ident(word.to_owned()),
    }
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: u32,
    col: u32,
    saw_newline: bool,
    /// Explicit stack of open `{` depths inside active `${ ... }` template expressions.
    template_braces: Vec<usize>,
    cur_brace_depth: usize,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
            saw_newline: false,
            template_braces: Vec::new(),
            cur_brace_depth: 0,
        }
    }

    fn span_here(&self, len: u32) -> Span {
        Span {
            line: self.line,
            col: self.col,
            len,
        }
    }

    fn peek_byte(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos.checked_add(offset)?).copied()
    }

    fn peek_char(&self) -> Option<char> {
        self.src.get(self.pos..)?.chars().next()
    }

    fn bump_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line = self.line.saturating_add(1);
            self.col = 1;
            self.saw_newline = true;
        } else if ch == '\r' {
            if self.peek_byte(0) == Some(b'\n') {
                self.pos += 1;
            }
            self.line = self.line.saturating_add(1);
            self.col = 1;
            self.saw_newline = true;
        } else {
            self.col = self.col.saturating_add(1);
        }
        Some(ch)
    }

    fn err(&self, span: Span, msg: impl Into<String>, hint: impl Into<String>) -> PtcDiagnostic {
        scrubbed_diagnostic(
            PtcDiagCode::E001UnsupportedSyntax,
            span.line,
            span.col,
            span.len.max(1),
            msg,
            hint,
            false,
        )
    }

    fn skip_ws_and_comments(&mut self) -> Result<(), PtcDiagnostic> {
        loop {
            let Some(ch) = self.peek_char() else {
                return Ok(());
            };
            if ch == ' '
                || ch == '\t'
                || ch == '\n'
                || ch == '\r'
                || ch == '\u{000B}'
                || ch == '\u{000C}'
            {
                let _ = self.bump_char();
                continue;
            }
            if ch == '/' && self.peek_byte(1) == Some(b'/') {
                let _ = self.bump_char();
                let _ = self.bump_char();
                while let Some(c) = self.peek_char() {
                    if c == '\n' || c == '\r' {
                        break;
                    }
                    if c == '\0' || crate::is_invisible_format(c) {
                        return Err(self.err(
                            self.span_here(1),
                            "invisible format or NUL character rejected in comment",
                            "Remove control, BiDi, or invisible Unicode characters.",
                        ));
                    }
                    let _ = self.bump_char();
                }
                continue;
            }
            if ch == '/' && self.peek_byte(1) == Some(b'*') {
                let start = self.span_here(2);
                let _ = self.bump_char();
                let _ = self.bump_char();
                let mut closed = false;
                while let Some(c) = self.peek_char() {
                    if c == '*' && self.peek_byte(1) == Some(b'/') {
                        let _ = self.bump_char();
                        let _ = self.bump_char();
                        closed = true;
                        break;
                    }
                    if c == '\0' || crate::is_invisible_format(c) {
                        return Err(self.err(
                            self.span_here(1),
                            "invisible format or NUL character rejected in comment",
                            "Remove control, BiDi, or invisible Unicode characters.",
                        ));
                    }
                    let _ = self.bump_char();
                }
                if !closed {
                    return Err(self.err(
                        start,
                        "unterminated block comment",
                        "Close the block comment with '*/'.",
                    ));
                }
                continue;
            }
            break;
        }
        Ok(())
    }

    fn read_escape(&mut self) -> Result<char, PtcDiagnostic> {
        let start = self.span_here(1);
        let Some(esc) = self.bump_char() else {
            return Err(self.err(
                start,
                "unterminated escape sequence",
                "Complete the escape sequence inside the string literal.",
            ));
        };
        match esc {
            'n' => Ok('\n'),
            'r' => Ok('\r'),
            't' => Ok('\t'),
            '\\' => Ok('\\'),
            '\'' => Ok('\''),
            '"' => Ok('"'),
            '`' => Ok('`'),
            '$' => Ok('$'),
            '0' => Ok('\0'),
            'u' => {
                if self.peek_byte(0) == Some(b'{') {
                    let _ = self.bump_char();
                    let mut hex = String::new();
                    while let Some(c) = self.peek_char() {
                        if c == '}' {
                            let _ = self.bump_char();
                            break;
                        }
                        if !c.is_ascii_hexdigit() || hex.len() >= 6 {
                            return Err(self.err(
                                self.span_here(1),
                                "invalid Unicode escape sequence",
                                "Use \\u{XXXX} with 1..6 hexadecimal digits.",
                            ));
                        }
                        hex.push(c);
                        let _ = self.bump_char();
                    }
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                        self.err(
                            start,
                            "invalid Unicode escape code point",
                            "Use a valid Unicode scalar value.",
                        )
                    })?;
                    char::from_u32(code).ok_or_else(|| {
                        self.err(
                            start,
                            "Unicode escape is not a valid scalar value",
                            "Avoid surrogate code points in string escapes.",
                        )
                    })
                } else {
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        let Some(c) = self.bump_char() else {
                            return Err(self.err(
                                start,
                                "truncated \\uXXXX escape",
                                "Provide exactly 4 hexadecimal digits.",
                            ));
                        };
                        if !c.is_ascii_hexdigit() {
                            return Err(self.err(
                                start,
                                "invalid \\uXXXX escape",
                                "Provide exactly 4 hexadecimal digits.",
                            ));
                        }
                        hex.push(c);
                    }
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                        self.err(start, "invalid \\uXXXX escape", "Use hexadecimal digits.")
                    })?;
                    char::from_u32(code).ok_or_else(|| {
                        self.err(
                            start,
                            "\\uXXXX escape is not a valid scalar value",
                            "Use a valid Unicode scalar value.",
                        )
                    })
                }
            }
            other => Err(self.err(
                start,
                format!("unsupported escape sequence '\\{other}'"),
                "Use standard escapes: \\n, \\r, \\t, \\\\, \\', \\\", \\0, or \\uXXXX.",
            )),
        }
    }

    fn lex_string(&mut self, quote: char) -> Result<Token, PtcDiagnostic> {
        let start = self.span_here(1);
        let start_pos = self.pos;
        let had_nl = self.saw_newline;
        self.saw_newline = false;
        let _ = self.bump_char(); // opening quote
        let mut out = String::new();
        while let Some(ch) = self.peek_char() {
            if ch == quote {
                let _ = self.bump_char();
                let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
                return Ok(Token {
                    kind: TokKind::Str(out),
                    span: Span {
                        line: start.line,
                        col: start.col,
                        len,
                    },
                    had_newline_before: had_nl,
                });
            }
            if ch == '\n' || ch == '\r' {
                return Err(self.err(
                    start,
                    "unterminated string literal",
                    "Close the string literal on the same line or use a template literal.",
                ));
            }
            if ch == '\\' {
                let _ = self.bump_char();
                out.push(self.read_escape()?);
            } else {
                let _ = self.bump_char();
                out.push(ch);
            }
        }
        Err(self.err(
            start,
            "unterminated string literal",
            "Close the string literal with a matching quote.",
        ))
    }

    fn lex_template_chunk(&mut self, is_continuation: bool) -> Result<Token, PtcDiagnostic> {
        let start = self.span_here(1);
        let start_pos = self.pos;
        let had_nl = self.saw_newline;
        self.saw_newline = false;
        if !is_continuation {
            let _ = self.bump_char(); // opening backtick
        }
        let mut out = String::new();
        while let Some(ch) = self.peek_char() {
            if ch == '`' {
                let _ = self.bump_char();
                let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
                let kind = if is_continuation {
                    TokKind::TemplateTail(out)
                } else {
                    TokKind::TemplateNoSub(out)
                };
                return Ok(Token {
                    kind,
                    span: Span {
                        line: start.line,
                        col: start.col,
                        len,
                    },
                    had_newline_before: had_nl,
                });
            }
            if ch == '$' && self.peek_byte(1) == Some(b'{') {
                let _ = self.bump_char();
                let _ = self.bump_char();
                self.template_braces.push(self.cur_brace_depth);
                self.cur_brace_depth = 0;
                let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
                let kind = if is_continuation {
                    TokKind::TemplateMiddle(out)
                } else {
                    TokKind::TemplateHead(out)
                };
                return Ok(Token {
                    kind,
                    span: Span {
                        line: start.line,
                        col: start.col,
                        len,
                    },
                    had_newline_before: had_nl,
                });
            }
            if ch == '\\' {
                let _ = self.bump_char();
                out.push(self.read_escape()?);
            } else {
                let _ = self.bump_char();
                out.push(ch);
            }
        }
        Err(self.err(
            start,
            "unterminated template literal",
            "Close the template literal with a backtick '`'.",
        ))
    }

    fn lex_number(&mut self) -> Result<Token, PtcDiagnostic> {
        let start = self.span_here(1);
        let start_pos = self.pos;
        let had_nl = self.saw_newline;
        self.saw_newline = false;

        if self.peek_byte(0) == Some(b'0') && matches!(self.peek_byte(1), Some(b'x') | Some(b'X')) {
            let _ = self.bump_char();
            let _ = self.bump_char();
            let hex_start = self.pos;
            while let Some(c) = self.peek_char() {
                if c.is_ascii_hexdigit() || c == '_' {
                    let _ = self.bump_char();
                } else {
                    break;
                }
            }
            let raw = self.src.get(hex_start..self.pos).unwrap_or("");
            let cleaned: String = raw.chars().filter(|&c| c != '_').collect();
            if cleaned.is_empty() {
                return Err(self.err(
                    start,
                    "invalid hexadecimal number literal",
                    "Add at least one hex digit after 0x.",
                ));
            }
            let val = u64::from_str_radix(&cleaned, 16).map_err(|_| {
                self.err(
                    start,
                    "hexadecimal literal overflows integer range",
                    "Use a smaller hexadecimal constant.",
                )
            })?;
            let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
            return Ok(Token {
                kind: TokKind::Number(val as f64),
                span: Span {
                    line: start.line,
                    col: start.col,
                    len,
                },
                had_newline_before: had_nl,
            });
        }

        while let Some(c) = self.peek_char() {
            if c.is_ascii_digit() || c == '_' {
                let _ = self.bump_char();
            } else {
                break;
            }
        }
        if self.peek_byte(0) == Some(b'.') && self.peek_byte(1).is_some_and(|b| b.is_ascii_digit())
        {
            let _ = self.bump_char();
            while let Some(c) = self.peek_char() {
                if c.is_ascii_digit() || c == '_' {
                    let _ = self.bump_char();
                } else {
                    break;
                }
            }
        }
        if matches!(self.peek_byte(0), Some(b'e') | Some(b'E')) {
            let _ = self.bump_char();
            if matches!(self.peek_byte(0), Some(b'+') | Some(b'-')) {
                let _ = self.bump_char();
            }
            let exp_start = self.pos;
            while let Some(c) = self.peek_char() {
                if c.is_ascii_digit() {
                    let _ = self.bump_char();
                } else {
                    break;
                }
            }
            if self.pos == exp_start {
                return Err(self.err(
                    start,
                    "invalid exponent in number literal",
                    "Add digits after 'e' or 'E'.",
                ));
            }
        }
        if let Some(c) = self.peek_char()
            && is_ident_start(c)
        {
            return Err(self.err(
                start,
                "invalid suffix on number literal",
                "Separate numbers from identifiers with whitespace or an operator.",
            ));
        }

        let raw = self.src.get(start_pos..self.pos).unwrap_or("");
        let cleaned: String = raw.chars().filter(|&c| c != '_').collect();
        let val = cleaned.parse::<f64>().map_err(|_| {
            self.err(
                start,
                "invalid number literal",
                "Use a valid IEEE-754 decimal or hex number literal.",
            )
        })?;
        let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
        Ok(Token {
            kind: TokKind::Number(val),
            span: Span {
                line: start.line,
                col: start.col,
                len,
            },
            had_newline_before: had_nl,
        })
    }

    fn lex_ident(&mut self) -> Token {
        let start = self.span_here(1);
        let start_pos = self.pos;
        let had_nl = self.saw_newline;
        self.saw_newline = false;
        while let Some(c) = self.peek_char() {
            if is_ident_continue(c) {
                let _ = self.bump_char();
            } else {
                break;
            }
        }
        let word = self.src.get(start_pos..self.pos).unwrap_or("");
        let len = u32::try_from(self.pos.saturating_sub(start_pos)).unwrap_or(u32::MAX);
        Token {
            kind: classify_word(word),
            span: Span {
                line: start.line,
                col: start.col,
                len,
            },
            had_newline_before: had_nl,
        }
    }

    fn next_token(&mut self) -> Result<Token, PtcDiagnostic> {
        self.skip_ws_and_comments()?;
        let Some(ch) = self.peek_char() else {
            return Ok(Token {
                kind: TokKind::Eof,
                span: self.span_here(0),
                had_newline_before: self.saw_newline,
            });
        };

        if ch == '\0' || crate::is_invisible_format(ch) {
            return Err(self.err(
                self.span_here(1),
                "invisible format or NUL character rejected in script",
                "Remove control, BiDi, or invisible Unicode characters.",
            ));
        }

        if ch == '\'' || ch == '"' {
            return self.lex_string(ch);
        }
        if ch == '`' {
            return self.lex_template_chunk(false);
        }
        if ch.is_ascii_digit() {
            return self.lex_number();
        }
        if is_ident_start(ch) {
            return Ok(self.lex_ident());
        }

        let start = self.span_here(1);
        let had_nl = self.saw_newline;
        self.saw_newline = false;

        // Template continuation closing brace.
        if ch == '}' && self.cur_brace_depth == 0 && !self.template_braces.is_empty() {
            let _ = self.bump_char();
            if let Some(prev) = self.template_braces.pop() {
                self.cur_brace_depth = prev;
            }
            return self.lex_template_chunk(true);
        }

        let b1 = self.peek_byte(1);
        let b2 = self.peek_byte(2);

        let (kind, count) = match (ch, b1, b2) {
            ('=', Some(b'='), Some(b'=')) => (TokKind::StrictEq, 3),
            ('!', Some(b'='), Some(b'=')) => (TokKind::StrictNe, 3),
            ('.', Some(b'.'), Some(b'.')) => (TokKind::Ellipsis, 3),
            ('=', Some(b'='), _) => (TokKind::LooseEq, 2),
            ('!', Some(b'='), _) => (TokKind::LooseNe, 2),
            ('=', Some(b'>'), _) => (TokKind::Arrow, 2),
            ('?', Some(b'?'), _) => (TokKind::Nullish, 2),
            ('?', Some(b'.'), _) => (TokKind::QDot, 2),
            ('&', Some(b'&'), _) => (TokKind::And, 2),
            ('|', Some(b'|'), _) => (TokKind::Or, 2),
            ('<', Some(b'='), _) => (TokKind::Le, 2),
            ('>', Some(b'='), _) => (TokKind::Ge, 2),
            ('+', Some(b'='), _) => (TokKind::PlusEq, 2),
            ('-', Some(b'='), _) => (TokKind::MinusEq, 2),
            ('*', Some(b'='), _) => (TokKind::StarEq, 2),
            ('/', Some(b'='), _) => (TokKind::SlashEq, 2),
            ('+', Some(b'+'), _) => (TokKind::PlusPlus, 2),
            ('-', Some(b'-'), _) => (TokKind::MinusMinus, 2),
            ('(', _, _) => (TokKind::LParen, 1),
            (')', _, _) => (TokKind::RParen, 1),
            ('[', _, _) => (TokKind::LBracket, 1),
            (']', _, _) => (TokKind::RBracket, 1),
            ('{', _, _) => {
                if !self.template_braces.is_empty() {
                    self.cur_brace_depth = self.cur_brace_depth.saturating_add(1);
                }
                (TokKind::LBrace, 1)
            }
            ('}', _, _) => {
                if !self.template_braces.is_empty() {
                    self.cur_brace_depth = self.cur_brace_depth.saturating_sub(1);
                }
                (TokKind::RBrace, 1)
            }
            (',', _, _) => (TokKind::Comma, 1),
            (';', _, _) => (TokKind::Semi, 1),
            (':', _, _) => (TokKind::Colon, 1),
            ('.', _, _) => (TokKind::Dot, 1),
            ('?', _, _) => (TokKind::Question, 1),
            ('<', _, _) => (TokKind::Lt, 1),
            ('>', _, _) => (TokKind::Gt, 1),
            ('+', _, _) => (TokKind::Plus, 1),
            ('-', _, _) => (TokKind::Minus, 1),
            ('*', _, _) => (TokKind::Star, 1),
            ('/', _, _) => (TokKind::Slash, 1),
            ('%', _, _) => (TokKind::Percent, 1),
            ('!', _, _) => (TokKind::Bang, 1),
            ('=', _, _) => (TokKind::Eq, 1),
            _ => {
                return Err(self.err(
                    start,
                    format!("unexpected character '{ch}'"),
                    "Use only untyped ptc-js/v1 JavaScript tokens.",
                ));
            }
        };

        for _ in 0..count {
            let _ = self.bump_char();
        }
        Ok(Token {
            kind,
            span: Span {
                line: start.line,
                col: start.col,
                len: count,
            },
            had_newline_before: had_nl,
        })
    }
}

/// Lexes untyped `ptc-js/v1` source text into a bounded token stream ending in [`TokKind::Eof`].
pub fn lex_script(src: &str) -> Result<Vec<Token>, PtcDiagnostic> {
    if src.len() > PTC_MAX_SCRIPT_BYTES {
        return Err(scrubbed_diagnostic(
            PtcDiagCode::E008BudgetExceeded,
            1,
            1,
            0,
            format!(
                "script byte length {} exceeds max {PTC_MAX_SCRIPT_BYTES}",
                src.len()
            ),
            "Shorten the ptc-js/v1 script to 64 KiB or fewer UTF-8 bytes.",
            false,
        ));
    }
    let mut lexer = Lexer::new(src);
    let mut tokens = Vec::new();
    loop {
        let tok = lexer.next_token()?;
        let is_eof = tok.kind == TokKind::Eof;
        tokens.push(tok);
        if is_eof {
            break;
        }
    }
    Ok(tokens)
}
