//! Zero-recursion explicit-stack parser for untyped `ptc-js/v1` (`MAX_AST_DEPTH = 64`).

use crate::ptc::lex::{Span, TokKind, Token, lex_script};
use crate::ptc::limits::{MAX_AST_DEPTH, scrubbed_diagnostic};
use srx_proto::ptc::{PtcDiagCode, PtcDiagnostic};

/// Parsed `ptc-js/v1` program.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

/// Binding pattern supporting identifiers and array/object destructuring.
#[derive(Clone, Debug, PartialEq)]
pub enum Pat {
    Ident(String, Span),
    Array(Vec<Pat>, Span),
    Object(Vec<(String, Pat)>, Span),
}

/// Assignment target.
#[derive(Clone, Debug, PartialEq)]
pub enum AssignTarget {
    Ident(String, Span),
    Member {
        obj: Box<Expr>,
        prop: String,
        span: Span,
    },
    Index {
        obj: Box<Expr>,
        idx: Box<Expr>,
        span: Span,
    },
}

/// Assignment operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
}

/// Unary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
    Not,
    Typeof,
}

/// Binary operator (strict equality only; `==` and `!=` are rejected at parse time).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Le,
    Gt,
    Ge,
    StrictEq,
    StrictNe,
    And,
    Or,
    Nullish,
}

/// Item inside an array literal.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayItem {
    Elem(Expr),
    Spread(Expr),
}

/// Item inside an object literal.
#[derive(Clone, Debug, PartialEq)]
pub enum ObjItem {
    Prop { key: String, val: Expr },
    Spread(Expr),
}

/// Body of an arrow function.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrowBody {
    Expr(Box<Expr>),
    Block(Vec<Stmt>),
}

/// Parsed statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    ConstDecl {
        pat: Pat,
        init: Expr,
        span: Span,
    },
    LetDecl {
        pat: Pat,
        init: Expr,
        span: Span,
    },
    Assign {
        target: AssignTarget,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
        span: Span,
    },
    ForOf {
        is_const: bool,
        pat: Pat,
        iter: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    ForIdx {
        init: Option<Box<Stmt>>,
        cond: Option<Expr>,
        update: Option<Box<Stmt>>,
        body: Vec<Stmt>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Return {
        value: Option<Expr>,
        span: Span,
    },
    TryCatch {
        try_body: Vec<Stmt>,
        catch_ident: Option<String>,
        catch_body: Vec<Stmt>,
        span: Span,
    },
    ExprStmt {
        expr: Expr,
        span: Span,
    },
}

/// Parsed expression with source span.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

/// Expression variants for untyped `ptc-js/v1`.
#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Null,
    Undefined,
    Bool(bool),
    Number(f64),
    Str(String),
    Ident(String),
    Template {
        quasis: Vec<String>,
        exprs: Vec<Expr>,
    },
    Array(Vec<ArrayItem>),
    Object(Vec<ObjItem>),
    Arrow {
        params: Vec<Pat>,
        body: ArrowBody,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Member {
        obj: Box<Expr>,
        prop: String,
        optional: bool,
    },
    Index {
        obj: Box<Expr>,
        idx: Box<Expr>,
        optional: bool,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<ArrayItem>,
    },
    AwaitToolCall {
        tool_expr: Box<Expr>,
        args_expr: Option<Box<Expr>>,
    },
    AwaitPromiseAllArray {
        items: Vec<Expr>,
    },
    AwaitPromiseAllMap {
        iter: Box<Expr>,
        param: Pat,
        body: ArrowBody,
    },
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| {
            // Token stream always ends with Eof; fallback to last token safely.
            &self.tokens[self.tokens.len().saturating_sub(1)]
        })
    }

    fn peek_at(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos.checked_add(offset)?)
    }

    fn bump(&mut self) -> Token {
        let idx = self.pos.min(self.tokens.len().saturating_sub(1));
        if self.pos < self.tokens.len().saturating_sub(1) {
            self.pos += 1;
        }
        self.tokens[idx].clone()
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

    fn ts_err(&self, span: Span, what: &str) -> PtcDiagnostic {
        self.err(
            span,
            format!("TypeScript annotation not supported: {what}"),
            "Emit untyped JavaScript (ptc-js/v1) without type annotations.",
        )
    }

    fn expect(&mut self, expected: &TokKind, desc: &str) -> Result<Token, PtcDiagnostic> {
        let tok = self.peek();
        if &tok.kind == expected {
            Ok(self.bump())
        } else {
            Err(self.err(
                tok.span,
                format!("expected {desc}"),
                format!("Add {desc} to complete the ptc-js/v1 statement."),
            ))
        }
    }

    fn eat_optional_semi(&mut self) {
        if self.peek().kind == TokKind::Semi {
            let _ = self.bump();
        }
    }

    fn check_depth(&self, depth: usize, span: Span) -> Result<(), PtcDiagnostic> {
        if depth > MAX_AST_DEPTH {
            return Err(self.err(
                span,
                format!("syntax nesting depth exceeds max {MAX_AST_DEPTH}"),
                "Flatten deeply nested blocks or expressions.",
            ));
        }
        Ok(())
    }

    /// Iterative lookahead for parenthesized arrow functions: `(params) => ...` or `(params): T => ...`.
    fn lookahead_paren_arrow(&self) -> Option<bool> {
        if self.peek().kind != TokKind::LParen {
            return None;
        }
        let mut depth = 0usize;
        let mut i = 0usize;
        while let Some(tok) = self.peek_at(i) {
            match tok.kind {
                TokKind::LParen => depth += 1,
                TokKind::RParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        let next = self.peek_at(i + 1)?;
                        if next.kind == TokKind::Arrow {
                            return Some(false);
                        }
                        if next.kind == TokKind::Colon {
                            // Scan for `=>` before `;`, `{`, `}`, EOF to detect TS return type.
                            let mut j = i + 2;
                            while let Some(t) = self.peek_at(j) {
                                match t.kind {
                                    TokKind::Arrow => return Some(true),
                                    TokKind::Semi
                                    | TokKind::LBrace
                                    | TokKind::RBrace
                                    | TokKind::Eof => {
                                        break;
                                    }
                                    _ => j += 1,
                                }
                                if j - i > 32 {
                                    break;
                                }
                            }
                        }
                        return None;
                    }
                }
                TokKind::Eof => return None,
                _ => {}
            }
            i += 1;
            if i > 256 {
                return None;
            }
        }
        None
    }

    /// Iterative lookahead to detect a `for (let i = ...; ...)` vs `for (let x of ...)` header.
    fn lookahead_for_is_of(&self) -> bool {
        let mut i = 0usize;
        let mut paren = 0usize;
        let mut bracket = 0usize;
        let mut brace = 0usize;
        while let Some(tok) = self.peek_at(i) {
            match tok.kind {
                TokKind::LParen => paren += 1,
                TokKind::RParen => {
                    if paren == 0 {
                        return false;
                    }
                    paren -= 1;
                }
                TokKind::LBracket => bracket += 1,
                TokKind::RBracket => bracket = bracket.saturating_sub(1),
                TokKind::LBrace => brace += 1,
                TokKind::RBrace => brace = brace.saturating_sub(1),
                TokKind::Of if paren == 0 && bracket == 0 && brace == 0 => return true,
                TokKind::Semi if paren == 0 && bracket == 0 && brace == 0 => return false,
                TokKind::Eof => return false,
                _ => {}
            }
            i += 1;
            if i > 256 {
                return false;
            }
        }
        false
    }

    /// Iterative pattern parser (zero Rust recursion).
    fn parse_pat(&mut self, base_depth: usize) -> Result<Pat, PtcDiagnostic> {
        enum PatFrame {
            Arr {
                items: Vec<Pat>,
                span: Span,
            },
            Obj {
                entries: Vec<(String, Pat)>,
                pending_key: Option<String>,
                span: Span,
            },
        }
        let mut stack: Vec<PatFrame> = Vec::new();
        loop {
            let cur_depth = base_depth.saturating_add(stack.len());
            self.check_depth(cur_depth, self.peek().span)?;

            // Check if awaiting value after `key:` inside an object pattern.
            let produced: Pat = match self.peek().kind.clone() {
                TokKind::Ident(name) => {
                    let span = self.bump().span;
                    if self.peek().kind == TokKind::Colon {
                        // In object pattern `{ a: b }`, colon renames; outside, it is a TS type!
                        if matches!(
                            stack.last(),
                            Some(PatFrame::Obj {
                                pending_key: None,
                                ..
                            })
                        ) {
                            let _ = self.bump();
                            if let Some(PatFrame::Obj { pending_key, .. }) = stack.last_mut() {
                                *pending_key = Some(name);
                            }
                            continue;
                        }
                        return Err(self.ts_err(self.peek().span, "parameter or binding type"));
                    }
                    Pat::Ident(name, span)
                }
                TokKind::LBracket => {
                    let span = self.bump().span;
                    if self.peek().kind == TokKind::RBracket {
                        let _ = self.bump();
                        Pat::Array(Vec::new(), span)
                    } else {
                        stack.push(PatFrame::Arr {
                            items: Vec::new(),
                            span,
                        });
                        continue;
                    }
                }
                TokKind::LBrace => {
                    let span = self.bump().span;
                    if self.peek().kind == TokKind::RBrace {
                        let _ = self.bump();
                        Pat::Object(Vec::new(), span)
                    } else {
                        stack.push(PatFrame::Obj {
                            entries: Vec::new(),
                            pending_key: None,
                            span,
                        });
                        continue;
                    }
                }
                _ => {
                    let tok = self.peek();
                    return Err(self.err(
                        tok.span,
                        "expected binding identifier or destructuring pattern",
                        "Use a variable name, [a, b], or { a, b } pattern.",
                    ));
                }
            };

            let mut pat = produced;
            loop {
                match stack.pop() {
                    None => return Ok(pat),
                    Some(PatFrame::Arr { mut items, span }) => {
                        items.push(pat);
                        if self.peek().kind == TokKind::Comma {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::RBracket {
                                let _ = self.bump();
                                pat = Pat::Array(items, span);
                                continue;
                            }
                            stack.push(PatFrame::Arr { items, span });
                            break;
                        }
                        let _ = self.expect(&TokKind::RBracket, "']'")?;
                        pat = Pat::Array(items, span);
                    }
                    Some(PatFrame::Obj {
                        mut entries,
                        pending_key,
                        span,
                    }) => {
                        let entry = match (pending_key, pat) {
                            (Some(k), p) => (k, p),
                            (None, Pat::Ident(k, s)) => (k.clone(), Pat::Ident(k, s)),
                            (None, _) => {
                                return Err(self.err(
                                    span,
                                    "nested destructuring requires 'key: pattern'",
                                    "Write '{ key: [a, b] }' or '{ key: alias }'.",
                                ));
                            }
                        };
                        entries.push(entry);
                        if self.peek().kind == TokKind::Comma {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::RBrace {
                                let _ = self.bump();
                                pat = Pat::Object(entries, span);
                                continue;
                            }
                            stack.push(PatFrame::Obj {
                                entries,
                                pending_key: None,
                                span,
                            });
                            break;
                        }
                        let _ = self.expect(&TokKind::RBrace, "'}'")?;
                        pat = Pat::Object(entries, span);
                    }
                }
            }
        }
    }

    fn parse_program_iterative(&mut self) -> Result<Program, PtcDiagnostic> {
        let stmts = self.parse_block_iterative(0, false)?;
        if self.peek().kind != TokKind::Eof {
            let tok = self.peek();
            return Err(self.err(
                tok.span,
                "unexpected trailing token",
                "Remove extra closing braces or unsupported top-level syntax.",
            ));
        }
        Ok(Program { stmts })
    }

    fn parse_block_iterative(
        &mut self,
        base_depth: usize,
        expect_rbrace: bool,
    ) -> Result<Vec<Stmt>, PtcDiagnostic> {
        enum BlockCont {
            IfThen {
                cond: Expr,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            IfElse {
                cond: Expr,
                then_body: Vec<Stmt>,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            ForOf {
                is_const: bool,
                pat: Pat,
                iter: Expr,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            ForIdx {
                init: Option<Box<Stmt>>,
                cond: Option<Expr>,
                update: Option<Box<Stmt>>,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            While {
                cond: Expr,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            TryBody {
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
            CatchBody {
                try_body: Vec<Stmt>,
                catch_ident: Option<String>,
                span: Span,
                saved_stmts: Vec<Stmt>,
            },
        }

        let mut stack: Vec<(BlockCont, bool)> = Vec::new();
        let mut cur_stmts: Vec<Stmt> = Vec::new();
        let mut cur_expect_rbrace = expect_rbrace;

        loop {
            let depth = base_depth.saturating_add(stack.len());
            self.check_depth(depth, self.peek().span)?;

            if self.peek().kind == TokKind::Semi {
                let _ = self.bump();
                continue;
            }

            let block_done = (cur_expect_rbrace && self.peek().kind == TokKind::RBrace)
                || (!cur_expect_rbrace && self.peek().kind == TokKind::Eof);

            if block_done {
                if cur_expect_rbrace {
                    let _ = self.expect(&TokKind::RBrace, "'}'")?;
                }
                let finished = cur_stmts;
                let Some((cont, prev_rbrace)) = stack.pop() else {
                    return Ok(finished);
                };
                cur_expect_rbrace = prev_rbrace;
                match cont {
                    BlockCont::IfThen {
                        cond,
                        span,
                        mut saved_stmts,
                    } => {
                        if self.peek().kind == TokKind::Else {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::If {
                                stack.push((
                                    BlockCont::IfElse {
                                        cond,
                                        then_body: finished,
                                        span,
                                        saved_stmts,
                                    },
                                    prev_rbrace,
                                ));
                                let if_span = self.bump().span;
                                let _ = self.expect(&TokKind::LParen, "'('")?;
                                let else_cond = self.parse_expr_iterative(depth + 1)?;
                                let _ = self.expect(&TokKind::RParen, "')'")?;
                                let _ = self.expect(&TokKind::LBrace, "'{'")?;
                                stack.push((
                                    BlockCont::IfThen {
                                        cond: else_cond,
                                        span: if_span,
                                        saved_stmts: Vec::new(),
                                    },
                                    false,
                                ));
                                cur_stmts = Vec::new();
                                cur_expect_rbrace = true;
                                continue;
                            }
                            let _ = self.expect(&TokKind::LBrace, "'{'")?;
                            stack.push((
                                BlockCont::IfElse {
                                    cond,
                                    then_body: finished,
                                    span,
                                    saved_stmts,
                                },
                                prev_rbrace,
                            ));
                            cur_stmts = Vec::new();
                            cur_expect_rbrace = true;
                            continue;
                        }
                        saved_stmts.push(Stmt::If {
                            cond,
                            then_body: finished,
                            else_body: Vec::new(),
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                    BlockCont::IfElse {
                        cond,
                        then_body,
                        span,
                        mut saved_stmts,
                    } => {
                        saved_stmts.push(Stmt::If {
                            cond,
                            then_body,
                            else_body: finished,
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                    BlockCont::ForOf {
                        is_const,
                        pat,
                        iter,
                        span,
                        mut saved_stmts,
                    } => {
                        saved_stmts.push(Stmt::ForOf {
                            is_const,
                            pat,
                            iter,
                            body: finished,
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                    BlockCont::ForIdx {
                        init,
                        cond,
                        update,
                        span,
                        mut saved_stmts,
                    } => {
                        saved_stmts.push(Stmt::ForIdx {
                            init,
                            cond,
                            update,
                            body: finished,
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                    BlockCont::While {
                        cond,
                        span,
                        mut saved_stmts,
                    } => {
                        saved_stmts.push(Stmt::While {
                            cond,
                            body: finished,
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                    BlockCont::TryBody { span, saved_stmts } => {
                        let catch_tok = self.expect(&TokKind::Catch, "'catch'")?;
                        let _ = catch_tok;
                        let catch_ident = if self.peek().kind == TokKind::LParen {
                            let _ = self.bump();
                            let name = match self.bump().kind {
                                TokKind::Ident(n) => n,
                                _ => {
                                    return Err(self.err(
                                        self.peek().span,
                                        "expected catch binding identifier",
                                        "Write 'catch (err) { ... }'.",
                                    ));
                                }
                            };
                            if self.peek().kind == TokKind::Colon {
                                return Err(self.ts_err(self.peek().span, "catch annotation"));
                            }
                            let _ = self.expect(&TokKind::RParen, "')'")?;
                            Some(name)
                        } else {
                            None
                        };
                        let _ = self.expect(&TokKind::LBrace, "'{'")?;
                        stack.push((
                            BlockCont::CatchBody {
                                try_body: finished,
                                catch_ident,
                                span,
                                saved_stmts,
                            },
                            prev_rbrace,
                        ));
                        cur_stmts = Vec::new();
                        cur_expect_rbrace = true;
                        continue;
                    }
                    BlockCont::CatchBody {
                        try_body,
                        catch_ident,
                        span,
                        mut saved_stmts,
                    } => {
                        saved_stmts.push(Stmt::TryCatch {
                            try_body,
                            catch_ident,
                            catch_body: finished,
                            span,
                        });
                        cur_stmts = saved_stmts;
                    }
                }
                // After closing an `else if` synthetic single-statement frame, pop the outer IfElse immediately.
                while !cur_expect_rbrace
                    && matches!(stack.last(), Some((BlockCont::IfElse { .. }, _)))
                {
                    if let Some((
                        BlockCont::IfElse {
                            cond,
                            then_body,
                            span,
                            mut saved_stmts,
                        },
                        outer_rbrace,
                    )) = stack.pop()
                    {
                        saved_stmts.push(Stmt::If {
                            cond,
                            then_body,
                            else_body: cur_stmts,
                            span,
                        });
                        cur_stmts = saved_stmts;
                        cur_expect_rbrace = outer_rbrace;
                    }
                }
                continue;
            }

            if self.peek().kind == TokKind::Eof && cur_expect_rbrace {
                return Err(self.err(
                    self.peek().span,
                    "unclosed block '{'",
                    "Add the matching closing brace '}'.",
                ));
            }

            // Parse next statement inside current block.
            match self.peek().kind.clone() {
                TokKind::BannedKw(kw) => {
                    let span = self.peek().span;
                    if matches!(
                        kw.as_str(),
                        "interface" | "type" | "enum" | "namespace" | "implements" | "readonly"
                    ) {
                        return Err(self.ts_err(span, &kw));
                    }
                    return Err(self.err(
                        span,
                        format!("unsupported keyword '{kw}'"),
                        "Use untyped ptc-js/v1 statements (const, let, if, for, while, try/catch, return).",
                    ));
                }
                TokKind::Const | TokKind::Let => {
                    let tok = self.bump();
                    let is_const = tok.kind == TokKind::Const;
                    let pat = self.parse_pat(depth + 1)?;
                    if self.peek().kind == TokKind::Colon {
                        return Err(self.ts_err(self.peek().span, "variable type annotation"));
                    }
                    let _ = self.expect(&TokKind::Eq, "'='")?;
                    let init = self.parse_expr_iterative(depth + 1)?;
                    self.eat_optional_semi();
                    cur_stmts.push(if is_const {
                        Stmt::ConstDecl {
                            pat,
                            init,
                            span: tok.span,
                        }
                    } else {
                        Stmt::LetDecl {
                            pat,
                            init,
                            span: tok.span,
                        }
                    });
                }
                TokKind::If => {
                    let span = self.bump().span;
                    let _ = self.expect(&TokKind::LParen, "'('")?;
                    let cond = self.parse_expr_iterative(depth + 1)?;
                    let _ = self.expect(&TokKind::RParen, "')'")?;
                    let _ = self.expect(&TokKind::LBrace, "'{'")?;
                    let saved = std::mem::take(&mut cur_stmts);
                    stack.push((
                        BlockCont::IfThen {
                            cond,
                            span,
                            saved_stmts: saved,
                        },
                        cur_expect_rbrace,
                    ));
                    cur_expect_rbrace = true;
                }
                TokKind::While => {
                    let span = self.bump().span;
                    let _ = self.expect(&TokKind::LParen, "'('")?;
                    let cond = self.parse_expr_iterative(depth + 1)?;
                    let _ = self.expect(&TokKind::RParen, "')'")?;
                    let _ = self.expect(&TokKind::LBrace, "'{'")?;
                    let saved = std::mem::take(&mut cur_stmts);
                    stack.push((
                        BlockCont::While {
                            cond,
                            span,
                            saved_stmts: saved,
                        },
                        cur_expect_rbrace,
                    ));
                    cur_expect_rbrace = true;
                }
                TokKind::For => {
                    let span = self.bump().span;
                    let _ = self.expect(&TokKind::LParen, "'('")?;
                    if self.lookahead_for_is_of() {
                        let decl = self.bump();
                        let is_const = match decl.kind {
                            TokKind::Const => true,
                            TokKind::Let => false,
                            _ => {
                                return Err(self.err(
                                    decl.span,
                                    "for..of requires 'const' or 'let'",
                                    "Write 'for (const item of items) { ... }'.",
                                ));
                            }
                        };
                        let pat = self.parse_pat(depth + 1)?;
                        let _ = self.expect(&TokKind::Of, "'of'")?;
                        let iter = self.parse_expr_iterative(depth + 1)?;
                        let _ = self.expect(&TokKind::RParen, "')'")?;
                        let _ = self.expect(&TokKind::LBrace, "'{'")?;
                        let saved = std::mem::take(&mut cur_stmts);
                        stack.push((
                            BlockCont::ForOf {
                                is_const,
                                pat,
                                iter,
                                span,
                                saved_stmts: saved,
                            },
                            cur_expect_rbrace,
                        ));
                        cur_expect_rbrace = true;
                    } else {
                        let init = if self.peek().kind == TokKind::Semi {
                            let _ = self.bump();
                            None
                        } else if matches!(self.peek().kind, TokKind::Const | TokKind::Let) {
                            let decl = self.bump();
                            let is_const = decl.kind == TokKind::Const;
                            let pat = self.parse_pat(depth + 1)?;
                            if self.peek().kind == TokKind::Colon {
                                return Err(self.ts_err(self.peek().span, "for-loop type"));
                            }
                            let _ = self.expect(&TokKind::Eq, "'='")?;
                            let expr = self.parse_expr_iterative(depth + 1)?;
                            let _ = self.expect(&TokKind::Semi, "';'")?;
                            Some(Box::new(if is_const {
                                Stmt::ConstDecl {
                                    pat,
                                    init: expr,
                                    span: decl.span,
                                }
                            } else {
                                Stmt::LetDecl {
                                    pat,
                                    init: expr,
                                    span: decl.span,
                                }
                            }))
                        } else {
                            let stmt = self.parse_simple_assign_or_expr(depth + 1)?;
                            let _ = self.expect(&TokKind::Semi, "';'")?;
                            Some(Box::new(stmt))
                        };
                        let cond = if self.peek().kind == TokKind::Semi {
                            None
                        } else {
                            Some(self.parse_expr_iterative(depth + 1)?)
                        };
                        let _ = self.expect(&TokKind::Semi, "';'")?;
                        let update = if self.peek().kind == TokKind::RParen {
                            None
                        } else {
                            Some(Box::new(self.parse_simple_assign_or_expr(depth + 1)?))
                        };
                        let _ = self.expect(&TokKind::RParen, "')'")?;
                        let _ = self.expect(&TokKind::LBrace, "'{'")?;
                        let saved = std::mem::take(&mut cur_stmts);
                        stack.push((
                            BlockCont::ForIdx {
                                init,
                                cond,
                                update,
                                span,
                                saved_stmts: saved,
                            },
                            cur_expect_rbrace,
                        ));
                        cur_expect_rbrace = true;
                    }
                }
                TokKind::Try => {
                    let span = self.bump().span;
                    let _ = self.expect(&TokKind::LBrace, "'{'")?;
                    let saved = std::mem::take(&mut cur_stmts);
                    stack.push((
                        BlockCont::TryBody {
                            span,
                            saved_stmts: saved,
                        },
                        cur_expect_rbrace,
                    ));
                    cur_expect_rbrace = true;
                }
                TokKind::Break => {
                    let span = self.bump().span;
                    self.eat_optional_semi();
                    cur_stmts.push(Stmt::Break(span));
                }
                TokKind::Continue => {
                    let span = self.bump().span;
                    self.eat_optional_semi();
                    cur_stmts.push(Stmt::Continue(span));
                }
                TokKind::Return => {
                    let span = self.bump().span;
                    let value = if matches!(
                        self.peek().kind,
                        TokKind::Semi | TokKind::RBrace | TokKind::Eof
                    ) || self.peek().had_newline_before
                    {
                        None
                    } else {
                        Some(self.parse_expr_iterative(depth + 1)?)
                    };
                    self.eat_optional_semi();
                    cur_stmts.push(Stmt::Return { value, span });
                }
                TokKind::RBrace => {
                    return Err(self.err(
                        self.peek().span,
                        "unexpected '}'",
                        "Remove the unmatched closing brace.",
                    ));
                }
                _ => {
                    let stmt = self.parse_simple_assign_or_expr(depth + 1)?;
                    self.eat_optional_semi();
                    cur_stmts.push(stmt);
                }
            }
        }
    }

    fn parse_simple_assign_or_expr(&mut self, depth: usize) -> Result<Stmt, PtcDiagnostic> {
        let lhs = self.parse_expr_iterative(depth)?;
        let span = self.peek().span;
        let op = match self.peek().kind {
            TokKind::Eq => Some(AssignOp::Assign),
            TokKind::PlusEq => Some(AssignOp::AddAssign),
            TokKind::MinusEq => Some(AssignOp::SubAssign),
            TokKind::StarEq => Some(AssignOp::MulAssign),
            TokKind::SlashEq => Some(AssignOp::DivAssign),
            TokKind::PlusPlus => {
                let _ = self.bump();
                let target = self.expr_to_target(lhs.clone())?;
                return Ok(Stmt::Assign {
                    target,
                    op: AssignOp::AddAssign,
                    value: Expr {
                        kind: ExprKind::Number(1.0),
                        span,
                    },
                    span: lhs.span,
                });
            }
            TokKind::MinusMinus => {
                let _ = self.bump();
                let target = self.expr_to_target(lhs.clone())?;
                return Ok(Stmt::Assign {
                    target,
                    op: AssignOp::SubAssign,
                    value: Expr {
                        kind: ExprKind::Number(1.0),
                        span,
                    },
                    span: lhs.span,
                });
            }
            _ => None,
        };
        if let Some(op) = op {
            let _ = self.bump();
            let rhs = self.parse_expr_iterative(depth)?;
            let target = self.expr_to_target(lhs)?;
            return Ok(Stmt::Assign {
                target,
                op,
                value: rhs,
                span,
            });
        }
        let expr_span = lhs.span;
        Ok(Stmt::ExprStmt {
            expr: lhs,
            span: expr_span,
        })
    }

    fn expr_to_target(&self, expr: Expr) -> Result<AssignTarget, PtcDiagnostic> {
        match expr.kind {
            ExprKind::Ident(name) => Ok(AssignTarget::Ident(name, expr.span)),
            ExprKind::Member {
                obj,
                prop,
                optional: false,
            } => Ok(AssignTarget::Member {
                obj,
                prop,
                span: expr.span,
            }),
            ExprKind::Index {
                obj,
                idx,
                optional: false,
            } => Ok(AssignTarget::Index {
                obj,
                idx,
                span: expr.span,
            }),
            _ => Err(self.err(
                expr.span,
                "invalid assignment target",
                "Assign only to a variable, object property, or array index.",
            )),
        }
    }

    fn parse_expr_iterative(&mut self, base_depth: usize) -> Result<Expr, PtcDiagnostic> {
        enum ExprOp {
            Binary(BinaryOp, u8, Span),
            Unary(UnaryOp, Span),
            Await(Span),
            Paren,
            Array {
                items: Vec<ArrayItem>,
                spread: bool,
                span: Span,
            },
            Object {
                items: Vec<ObjItem>,
                pending_key: Option<String>,
                spread: bool,
                span: Span,
            },
            Call {
                callee: Expr,
                args: Vec<ArrayItem>,
                spread: bool,
                span: Span,
            },
            Index {
                obj: Expr,
                optional: bool,
                span: Span,
            },
            TernaryCond {
                cond: Expr,
                span: Span,
            },
            TernaryElse {
                cond: Expr,
                then_expr: Expr,
                span: Span,
            },
            Template {
                quasis: Vec<String>,
                exprs: Vec<Expr>,
                span: Span,
            },
            ArrowExpr {
                params: Vec<Pat>,
                span: Span,
            },
        }

        let mut ops: Vec<ExprOp> = Vec::new();
        let mut vals: Vec<Expr> = Vec::new();
        let mut expect_operand = true;

        loop {
            self.check_depth(base_depth.saturating_add(ops.len()), self.peek().span)?;

            if expect_operand {
                // Handle empty container closes immediately.
                if let Some(ExprOp::Array { items, span, .. }) = ops.last()
                    && items.is_empty()
                    && self.peek().kind == TokKind::RBracket
                {
                    let sp = *span;
                    let _ = self.bump();
                    let _ = ops.pop();
                    vals.push(Expr {
                        kind: ExprKind::Array(Vec::new()),
                        span: sp,
                    });
                    expect_operand = false;
                    continue;
                }
                if let Some(ExprOp::Object {
                    items,
                    pending_key: None,
                    span,
                    ..
                }) = ops.last()
                    && items.is_empty()
                    && self.peek().kind == TokKind::RBrace
                {
                    let sp = *span;
                    let _ = self.bump();
                    let _ = ops.pop();
                    vals.push(Expr {
                        kind: ExprKind::Object(Vec::new()),
                        span: sp,
                    });
                    expect_operand = false;
                    continue;
                }
                if let Some(ExprOp::Call { args, span, .. }) = ops.last()
                    && args.is_empty()
                    && self.peek().kind == TokKind::RParen
                {
                    let sp = *span;
                    let _ = self.bump();
                    if let Some(ExprOp::Call { callee, .. }) = ops.pop() {
                        vals.push(Expr {
                            kind: ExprKind::Call {
                                callee: Box::new(callee),
                                args: Vec::new(),
                            },
                            span: sp,
                        });
                    }
                    expect_operand = false;
                    continue;
                }

                // Prefix / primary
                match self.peek().kind.clone() {
                    TokKind::Null => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Null,
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::Undefined => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Undefined,
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::True => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Bool(true),
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::False => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Bool(false),
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::Number(n) => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Number(n),
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::Str(s) => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Str(s),
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::TemplateNoSub(s) => {
                        let span = self.bump().span;
                        vals.push(Expr {
                            kind: ExprKind::Str(s),
                            span,
                        });
                        expect_operand = false;
                    }
                    TokKind::TemplateHead(s) => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Template {
                            quasis: vec![s],
                            exprs: Vec::new(),
                            span,
                        });
                        expect_operand = true;
                    }
                    TokKind::Ident(name) => {
                        // Object literal key `{ key: expr }` or shorthand `{ key }`
                        if let Some(ExprOp::Object {
                            pending_key: None,
                            spread: false,
                            ..
                        }) = ops.last()
                        {
                            let span = self.bump().span;
                            if self.peek().kind == TokKind::Colon {
                                let _ = self.bump();
                                if let Some(ExprOp::Object { pending_key, .. }) = ops.last_mut() {
                                    *pending_key = Some(name);
                                }
                                expect_operand = true;
                                continue;
                            }
                            if matches!(self.peek().kind, TokKind::Comma | TokKind::RBrace) {
                                vals.push(Expr {
                                    kind: ExprKind::Ident(name.clone()),
                                    span,
                                });
                                if let Some(ExprOp::Object { pending_key, .. }) = ops.last_mut() {
                                    *pending_key = Some(name);
                                }
                                expect_operand = false;
                                continue;
                            }
                            return Err(self.err(
                                self.peek().span,
                                "expected ':' or ',' in object literal",
                                "Write '{ key: value }' or shorthand '{ key }'.",
                            ));
                        }
                        let span = self.bump().span;
                        if self.peek().kind == TokKind::Arrow {
                            let _ = self.bump();
                            let params = vec![Pat::Ident(name, span)];
                            if self.peek().kind == TokKind::LBrace {
                                let _ = self.bump();
                                let body = self.parse_block_iterative(
                                    base_depth.saturating_add(ops.len()) + 1,
                                    true,
                                )?;
                                vals.push(Expr {
                                    kind: ExprKind::Arrow {
                                        params,
                                        body: ArrowBody::Block(body),
                                    },
                                    span,
                                });
                                expect_operand = false;
                            } else {
                                ops.push(ExprOp::ArrowExpr { params, span });
                                expect_operand = true;
                            }
                        } else {
                            vals.push(Expr {
                                kind: ExprKind::Ident(name),
                                span,
                            });
                            expect_operand = false;
                        }
                    }
                    TokKind::Minus => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Unary(UnaryOp::Neg, span));
                    }
                    TokKind::Plus => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Unary(UnaryOp::Pos, span));
                    }
                    TokKind::Bang => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Unary(UnaryOp::Not, span));
                    }
                    TokKind::Typeof => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Unary(UnaryOp::Typeof, span));
                    }
                    TokKind::Await => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Await(span));
                    }
                    TokKind::Ellipsis => {
                        let span = self.bump().span;
                        match ops.last_mut() {
                            Some(ExprOp::Array { spread, .. })
                            | Some(ExprOp::Call { spread, .. })
                            | Some(ExprOp::Object {
                                spread,
                                pending_key: None,
                                ..
                            }) => {
                                *spread = true;
                            }
                            _ => {
                                return Err(self.err(
                                    span,
                                    "unexpected spread operator '...'",
                                    "Use '...' only inside array, object, or call arguments.",
                                ));
                            }
                        }
                    }
                    TokKind::LParen => {
                        if let Some(has_ts_ret) = self.lookahead_paren_arrow() {
                            let span = self.bump().span;
                            let mut params = Vec::new();
                            if self.peek().kind != TokKind::RParen {
                                loop {
                                    let p =
                                        self.parse_pat(base_depth.saturating_add(ops.len()) + 1)?;
                                    if self.peek().kind == TokKind::Colon {
                                        return Err(self.ts_err(
                                            self.peek().span,
                                            "arrow parameter type annotation",
                                        ));
                                    }
                                    params.push(p);
                                    if self.peek().kind == TokKind::Comma {
                                        let _ = self.bump();
                                        if self.peek().kind == TokKind::RParen {
                                            break;
                                        }
                                    } else {
                                        break;
                                    }
                                }
                            }
                            let _ = self.expect(&TokKind::RParen, "')'")?;
                            if has_ts_ret {
                                return Err(
                                    self.ts_err(self.peek().span, "arrow return type annotation")
                                );
                            }
                            let _ = self.expect(&TokKind::Arrow, "'=>'")?;
                            if self.peek().kind == TokKind::LBrace {
                                let _ = self.bump();
                                let body = self.parse_block_iterative(
                                    base_depth.saturating_add(ops.len()) + 1,
                                    true,
                                )?;
                                vals.push(Expr {
                                    kind: ExprKind::Arrow {
                                        params,
                                        body: ArrowBody::Block(body),
                                    },
                                    span,
                                });
                                expect_operand = false;
                            } else {
                                ops.push(ExprOp::ArrowExpr { params, span });
                                expect_operand = true;
                            }
                        } else {
                            let _ = self.bump();
                            ops.push(ExprOp::Paren);
                        }
                    }
                    TokKind::LBracket => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Array {
                            items: Vec::new(),
                            spread: false,
                            span,
                        });
                    }
                    TokKind::LBrace => {
                        let span = self.bump().span;
                        ops.push(ExprOp::Object {
                            items: Vec::new(),
                            pending_key: None,
                            spread: false,
                            span,
                        });
                    }
                    TokKind::BannedKw(kw) => {
                        let span = self.peek().span;
                        if matches!(
                            kw.as_str(),
                            "as" | "interface" | "type" | "enum" | "readonly"
                        ) {
                            return Err(self.ts_err(span, &kw));
                        }
                        return Err(self.err(
                            span,
                            format!("unsupported keyword '{kw}'"),
                            "Use untyped ptc-js/v1 expressions only.",
                        ));
                    }
                    _ => {
                        let tok = self.peek();
                        return Err(self.err(
                            tok.span,
                            "expected expression",
                            "Provide a valid ptc-js/v1 literal, identifier, or expression.",
                        ));
                    }
                }
                continue;
            }

            // Postfix operators: `.`, `?.`, `[`, `(`
            match self.peek().kind {
                TokKind::Dot | TokKind::QDot => {
                    let optional = self.bump().kind == TokKind::QDot;
                    if optional && self.peek().kind == TokKind::LBracket {
                        let span = self.bump().span;
                        let Some(obj) = vals.pop() else {
                            return Err(self.err(span, "missing object", "Provide an object."));
                        };
                        ops.push(ExprOp::Index {
                            obj,
                            optional: true,
                            span,
                        });
                        expect_operand = true;
                        continue;
                    }
                    let prop_tok = self.bump();
                    let prop = match prop_tok.kind {
                        TokKind::Ident(name) => name,
                        TokKind::Of => "of".to_owned(),
                        TokKind::In => "in".to_owned(),
                        TokKind::Typeof => "typeof".to_owned(),
                        TokKind::BannedKw(kw) => kw,
                        _ => {
                            return Err(self.err(
                                prop_tok.span,
                                "expected property name after '.'",
                                "Provide a valid identifier after '.' or '?.'.",
                            ));
                        }
                    };
                    let Some(obj) = vals.pop() else {
                        return Err(self.err(
                            prop_tok.span,
                            "missing object expression",
                            "Provide an object before '.'.",
                        ));
                    };
                    let sp = obj.span;
                    vals.push(Expr {
                        kind: ExprKind::Member {
                            obj: Box::new(obj),
                            prop,
                            optional,
                        },
                        span: sp,
                    });
                    continue;
                }
                TokKind::LBracket => {
                    let span = self.bump().span;
                    let Some(obj) = vals.pop() else {
                        return Err(self.err(
                            span,
                            "missing object",
                            "Provide an array or object.",
                        ));
                    };
                    ops.push(ExprOp::Index {
                        obj,
                        optional: false,
                        span,
                    });
                    expect_operand = true;
                    continue;
                }
                TokKind::LParen => {
                    let span = self.bump().span;
                    let Some(callee) = vals.pop() else {
                        return Err(self.err(span, "missing callee", "Provide a function name."));
                    };
                    ops.push(ExprOp::Call {
                        callee,
                        args: Vec::new(),
                        spread: false,
                        span,
                    });
                    expect_operand = true;
                    continue;
                }
                _ => {}
            }

            // Reject loose equality explicitly with crisp fix_hint.
            if matches!(self.peek().kind, TokKind::LooseEq | TokKind::LooseNe) {
                let tok = self.bump();
                let op_str = if tok.kind == TokKind::LooseEq {
                    "=="
                } else {
                    "!="
                };
                return Err(self.err(
                    tok.span,
                    format!("loose equality '{op_str}' is forbidden"),
                    "Use strict equality '===' or '!==' instead.",
                ));
            }
            if matches!(&self.peek().kind, TokKind::BannedKw(kw) if kw == "as") {
                return Err(self.ts_err(self.peek().span, "'as' type assertion"));
            }

            // Fold unary and await operators before checking binary precedence.
            while let Some(top) = ops.last() {
                match top {
                    ExprOp::Unary(_, _) | ExprOp::Await(_) => {
                        let Some(val) = vals.pop() else {
                            break;
                        };
                        let Some(op) = ops.pop() else {
                            vals.push(val);
                            break;
                        };
                        let folded = match op {
                            ExprOp::Unary(u, sp) => Expr {
                                kind: ExprKind::Unary {
                                    op: u,
                                    operand: Box::new(val),
                                },
                                span: sp,
                            },
                            ExprOp::Await(sp) => self.lower_await(val, sp)?,
                            _ => val,
                        };
                        vals.push(folded);
                    }
                    _ => break,
                }
            }

            // Check binary operator precedence.
            if let Some((bin_op, prec, is_right)) = binary_op_info(&self.peek().kind) {
                let op_span = self.peek().span;
                while let Some(ExprOp::Binary(_, top_prec, _)) = ops.last() {
                    if *top_prec > prec || (*top_prec == prec && !is_right) {
                        let Some(ExprOp::Binary(b, _, sp)) = ops.pop() else {
                            break;
                        };
                        let (Some(right), Some(left)) = (vals.pop(), vals.pop()) else {
                            return Err(self.err(
                                sp,
                                "missing binary operand",
                                "Complete the binary expression.",
                            ));
                        };
                        vals.push(Expr {
                            kind: ExprKind::Binary {
                                op: b,
                                left: Box::new(left),
                                right: Box::new(right),
                            },
                            span: sp,
                        });
                    } else {
                        break;
                    }
                }
                let _ = self.bump();
                ops.push(ExprOp::Binary(bin_op, prec, op_span));
                expect_operand = true;
                continue;
            }

            // Ternary `?`
            if self.peek().kind == TokKind::Question {
                let q_span = self.bump().span;
                // Fold all binary ops (lower precedence than binary).
                while let Some(ExprOp::Binary(_, _, _)) = ops.last() {
                    let Some(ExprOp::Binary(b, _, sp)) = ops.pop() else {
                        break;
                    };
                    let (Some(right), Some(left)) = (vals.pop(), vals.pop()) else {
                        return Err(self.err(sp, "missing binary operand", "Complete expression."));
                    };
                    vals.push(Expr {
                        kind: ExprKind::Binary {
                            op: b,
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        span: sp,
                    });
                }
                let Some(cond) = vals.pop() else {
                    return Err(self.err(q_span, "missing ternary condition", "Add condition."));
                };
                ops.push(ExprOp::TernaryCond { cond, span: q_span });
                expect_operand = true;
                continue;
            }

            // Fold remaining binary / arrow-expr operators before closing delimiters.
            while let Some(top) = ops.last() {
                match top {
                    ExprOp::Binary(_, _, _) => {
                        let Some(ExprOp::Binary(b, _, sp)) = ops.pop() else {
                            break;
                        };
                        let (Some(right), Some(left)) = (vals.pop(), vals.pop()) else {
                            return Err(self.err(sp, "missing binary operand", "Complete expr."));
                        };
                        vals.push(Expr {
                            kind: ExprKind::Binary {
                                op: b,
                                left: Box::new(left),
                                right: Box::new(right),
                            },
                            span: sp,
                        });
                    }
                    ExprOp::ArrowExpr { .. } => {
                        let Some(ExprOp::ArrowExpr { params, span }) = ops.pop() else {
                            break;
                        };
                        let Some(body_expr) = vals.pop() else {
                            return Err(self.err(span, "missing arrow body", "Add body expr."));
                        };
                        vals.push(Expr {
                            kind: ExprKind::Arrow {
                                params,
                                body: ArrowBody::Expr(Box::new(body_expr)),
                            },
                            span,
                        });
                    }
                    _ => break,
                }
            }

            // Handle delimiter matching top of `ops`.
            match ops.last() {
                None => {
                    return vals.pop().ok_or_else(|| {
                        self.err(
                            self.peek().span,
                            "empty expression",
                            "Provide a valid expression.",
                        )
                    });
                }
                Some(ExprOp::Paren) => {
                    let _ = self.expect(&TokKind::RParen, "')'")?;
                    let _ = ops.pop();
                    expect_operand = false;
                }
                Some(ExprOp::Index { .. }) => {
                    let _ = self.expect(&TokKind::RBracket, "']'")?;
                    let Some(idx) = vals.pop() else {
                        return Err(self.err(self.peek().span, "missing index", "Add index expr."));
                    };
                    if let Some(ExprOp::Index {
                        obj,
                        optional,
                        span,
                    }) = ops.pop()
                    {
                        vals.push(Expr {
                            kind: ExprKind::Index {
                                obj: Box::new(obj),
                                idx: Box::new(idx),
                                optional,
                            },
                            span,
                        });
                    }
                    expect_operand = false;
                }
                Some(ExprOp::Array { .. }) => {
                    let Some(val) = vals.pop() else {
                        return Err(self.err(self.peek().span, "missing element", "Add element."));
                    };
                    if let Some(ExprOp::Array {
                        items,
                        spread,
                        span,
                    }) = ops.last_mut()
                    {
                        let sp = *span;
                        items.push(if *spread {
                            ArrayItem::Spread(val)
                        } else {
                            ArrayItem::Elem(val)
                        });
                        *spread = false;
                        if self.peek().kind == TokKind::Comma {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::RBracket {
                                let _ = self.bump();
                                let done_items = std::mem::take(items);
                                let _ = ops.pop();
                                vals.push(Expr {
                                    kind: ExprKind::Array(done_items),
                                    span: sp,
                                });
                                expect_operand = false;
                            } else {
                                expect_operand = true;
                            }
                        } else {
                            let _ = self.expect(&TokKind::RBracket, "']'")?;
                            let done_items = std::mem::take(items);
                            let _ = ops.pop();
                            vals.push(Expr {
                                kind: ExprKind::Array(done_items),
                                span: sp,
                            });
                            expect_operand = false;
                        }
                    }
                }
                Some(ExprOp::Object { .. }) => {
                    let Some(val) = vals.pop() else {
                        return Err(self.err(
                            self.peek().span,
                            "missing property value",
                            "Add val.",
                        ));
                    };
                    if let Some(ExprOp::Object {
                        items,
                        pending_key,
                        spread,
                        span,
                    }) = ops.last_mut()
                    {
                        let sp = *span;
                        if *spread {
                            items.push(ObjItem::Spread(val));
                            *spread = false;
                        } else if let Some(key) = pending_key.take() {
                            items.push(ObjItem::Prop { key, val });
                        } else {
                            return Err(self.err(
                                sp,
                                "missing object property key",
                                "Write '{ key: value }'.",
                            ));
                        }
                        if self.peek().kind == TokKind::Comma {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::RBrace {
                                let _ = self.bump();
                                let done_items = std::mem::take(items);
                                let _ = ops.pop();
                                vals.push(Expr {
                                    kind: ExprKind::Object(done_items),
                                    span: sp,
                                });
                                expect_operand = false;
                            } else {
                                expect_operand = true;
                            }
                        } else {
                            let _ = self.expect(&TokKind::RBrace, "'}'")?;
                            let done_items = std::mem::take(items);
                            let _ = ops.pop();
                            vals.push(Expr {
                                kind: ExprKind::Object(done_items),
                                span: sp,
                            });
                            expect_operand = false;
                        }
                    }
                }
                Some(ExprOp::Call { .. }) => {
                    let Some(val) = vals.pop() else {
                        return Err(self.err(self.peek().span, "missing call arg", "Add arg."));
                    };
                    if let Some(ExprOp::Call {
                        callee,
                        args,
                        spread,
                        span,
                    }) = ops.last_mut()
                    {
                        let sp = *span;
                        args.push(if *spread {
                            ArrayItem::Spread(val)
                        } else {
                            ArrayItem::Elem(val)
                        });
                        *spread = false;
                        if self.peek().kind == TokKind::Comma {
                            let _ = self.bump();
                            if self.peek().kind == TokKind::RParen {
                                let _ = self.bump();
                                let done_args = std::mem::take(args);
                                let done_callee = callee.clone();
                                let _ = ops.pop();
                                vals.push(Expr {
                                    kind: ExprKind::Call {
                                        callee: Box::new(done_callee),
                                        args: done_args,
                                    },
                                    span: sp,
                                });
                                expect_operand = false;
                            } else {
                                expect_operand = true;
                            }
                        } else {
                            let _ = self.expect(&TokKind::RParen, "')'")?;
                            let done_args = std::mem::take(args);
                            let done_callee = callee.clone();
                            let _ = ops.pop();
                            vals.push(Expr {
                                kind: ExprKind::Call {
                                    callee: Box::new(done_callee),
                                    args: done_args,
                                },
                                span: sp,
                            });
                            expect_operand = false;
                        }
                    }
                }
                Some(ExprOp::TernaryCond { .. }) => {
                    let _ = self.expect(&TokKind::Colon, "':' in ternary expression")?;
                    let Some(then_expr) = vals.pop() else {
                        return Err(self.err(
                            self.peek().span,
                            "missing ternary branch",
                            "Add expr.",
                        ));
                    };
                    if let Some(ExprOp::TernaryCond { cond, span }) = ops.pop() {
                        ops.push(ExprOp::TernaryElse {
                            cond,
                            then_expr,
                            span,
                        });
                    }
                    expect_operand = true;
                }
                Some(ExprOp::TernaryElse { .. }) => {
                    let Some(else_expr) = vals.pop() else {
                        return Err(self.err(
                            self.peek().span,
                            "missing ternary else",
                            "Add expr.",
                        ));
                    };
                    if let Some(ExprOp::TernaryElse {
                        cond,
                        then_expr,
                        span,
                    }) = ops.pop()
                    {
                        vals.push(Expr {
                            kind: ExprKind::Ternary {
                                cond: Box::new(cond),
                                then_expr: Box::new(then_expr),
                                else_expr: Box::new(else_expr),
                            },
                            span,
                        });
                    }
                    expect_operand = false;
                }
                Some(ExprOp::Template { .. }) => {
                    let Some(expr) = vals.pop() else {
                        return Err(self.err(
                            self.peek().span,
                            "missing template expr",
                            "Add expr.",
                        ));
                    };
                    let next = self.bump();
                    if let Some(ExprOp::Template {
                        quasis,
                        exprs,
                        span,
                    }) = ops.last_mut()
                    {
                        exprs.push(expr);
                        let sp = *span;
                        match next.kind {
                            TokKind::TemplateMiddle(s) => {
                                quasis.push(s);
                                expect_operand = true;
                            }
                            TokKind::TemplateTail(s) => {
                                quasis.push(s);
                                let q = std::mem::take(quasis);
                                let e = std::mem::take(exprs);
                                let _ = ops.pop();
                                vals.push(Expr {
                                    kind: ExprKind::Template {
                                        quasis: q,
                                        exprs: e,
                                    },
                                    span: sp,
                                });
                                expect_operand = false;
                            }
                            _ => {
                                return Err(self.err(
                                    next.span,
                                    "unterminated template interpolation",
                                    "Close '${...}' with '}' and complete the template with '`'.",
                                ));
                            }
                        }
                    }
                }
                Some(ExprOp::Unary(_, _))
                | Some(ExprOp::Await(_))
                | Some(ExprOp::Binary(_, _, _))
                | Some(ExprOp::ArrowExpr { .. }) => {
                    unreachable!()
                }
            }
        }
    }

    fn lower_await(&self, val: Expr, span: Span) -> Result<Expr, PtcDiagnostic> {
        let ExprKind::Call { callee, args } = val.kind else {
            return Err(self.err(
                span,
                "'await' is only allowed on tools.call(...) or Promise.all(...)",
                "Use 'await tools.call(\"name\", args)' or 'await Promise.all([...])'.",
            ));
        };
        if let ExprKind::Member {
            obj,
            prop,
            optional: false,
        } = callee.kind
        {
            if matches!(&obj.kind, ExprKind::Ident(name) if name == "tools") && prop == "call" {
                let mut iter = args.into_iter();
                let Some(ArrayItem::Elem(tool_expr)) = iter.next() else {
                    return Err(scrubbed_diagnostic(
                        PtcDiagCode::E002DynamicToolLookup,
                        span.line,
                        span.col,
                        span.len.max(1),
                        "tools.call requires a string literal tool name",
                        "Pass a literal name such as tools.call(\"read_file\", { path: \"a.rs\" }).",
                        false,
                    ));
                };
                let args_expr = match iter.next() {
                    None => None,
                    Some(ArrayItem::Elem(e)) => Some(Box::new(e)),
                    Some(ArrayItem::Spread(_)) => {
                        return Err(self.err(
                            span,
                            "spread arguments are not allowed in tools.call",
                            "Pass an explicit object literal as the second argument.",
                        ));
                    }
                };
                if iter.next().is_some() {
                    return Err(self.err(
                        span,
                        "tools.call accepts at most 2 arguments (name, args)",
                        "Remove extra arguments from tools.call.",
                    ));
                }
                return Ok(Expr {
                    kind: ExprKind::AwaitToolCall {
                        tool_expr: Box::new(tool_expr),
                        args_expr,
                    },
                    span,
                });
            }
            if matches!(&obj.kind, ExprKind::Ident(name) if name == "Promise") && prop == "all" {
                if args.len() != 1 {
                    return Err(scrubbed_diagnostic(
                        PtcDiagCode::E005MixedPromiseAll,
                        span.line,
                        span.col,
                        span.len.max(1),
                        "Promise.all expects exactly one array or .map(...) argument",
                        "Write await Promise.all([...]) or await Promise.all(items.map(x => tools.call(...))).",
                        false,
                    ));
                }
                let Some(ArrayItem::Elem(arg)) = args.into_iter().next() else {
                    return Err(scrubbed_diagnostic(
                        PtcDiagCode::E005MixedPromiseAll,
                        span.line,
                        span.col,
                        span.len.max(1),
                        "spread argument not allowed in Promise.all",
                        "Pass an array literal or items.map(...) call.",
                        false,
                    ));
                };
                match arg.kind {
                    ExprKind::Array(items) => {
                        let mut exprs = Vec::with_capacity(items.len());
                        for item in items {
                            match item {
                                ArrayItem::Elem(e) => exprs.push(e),
                                ArrayItem::Spread(_) => {
                                    return Err(scrubbed_diagnostic(
                                        PtcDiagCode::E005MixedPromiseAll,
                                        span.line,
                                        span.col,
                                        span.len.max(1),
                                        "spread element not allowed inside Promise.all([...])",
                                        "List explicit tools.call(...) items or use items.map(...).",
                                        false,
                                    ));
                                }
                            }
                        }
                        return Ok(Expr {
                            kind: ExprKind::AwaitPromiseAllArray { items: exprs },
                            span,
                        });
                    }
                    ExprKind::Call {
                        callee: map_callee,
                        args: map_args,
                    } => {
                        if let ExprKind::Member {
                            obj: iter,
                            prop: mprop,
                            optional: false,
                        } = map_callee.kind
                            && mprop == "map"
                            && map_args.len() == 1
                            && let Some(ArrayItem::Elem(Expr {
                                kind: ExprKind::Arrow { params, body },
                                ..
                            })) = map_args.into_iter().next()
                            && params.len() == 1
                            && let Some(param) = params.into_iter().next()
                        {
                            return Ok(Expr {
                                kind: ExprKind::AwaitPromiseAllMap { iter, param, body },
                                span,
                            });
                        }
                        return Err(scrubbed_diagnostic(
                            PtcDiagCode::E005MixedPromiseAll,
                            span.line,
                            span.col,
                            span.len.max(1),
                            "Promise.all only supports an array of tools.call(...) or items.map(x => tools.call(...))",
                            "Use await Promise.all(items.map(x => tools.call(\"read_file\", { path: x }))).",
                            false,
                        ));
                    }
                    _ => {
                        return Err(scrubbed_diagnostic(
                            PtcDiagCode::E005MixedPromiseAll,
                            span.line,
                            span.col,
                            span.len.max(1),
                            "Promise.all requires an array literal or .map(...) call",
                            "Pass an array of tools.call(...) expressions.",
                            false,
                        ));
                    }
                }
            }
        }
        Err(self.err(
            span,
            "'await' is only allowed on tools.call(...) or Promise.all(...)",
            "Await only host tool calls or Promise.all waves.",
        ))
    }
}

fn binary_op_info(tok: &TokKind) -> Option<(BinaryOp, u8, bool)> {
    match tok {
        TokKind::Nullish => Some((BinaryOp::Nullish, 1, false)),
        TokKind::Or => Some((BinaryOp::Or, 2, false)),
        TokKind::And => Some((BinaryOp::And, 3, false)),
        TokKind::StrictEq => Some((BinaryOp::StrictEq, 4, false)),
        TokKind::StrictNe => Some((BinaryOp::StrictNe, 4, false)),
        TokKind::Lt => Some((BinaryOp::Lt, 5, false)),
        TokKind::Le => Some((BinaryOp::Le, 5, false)),
        TokKind::Gt => Some((BinaryOp::Gt, 5, false)),
        TokKind::Ge => Some((BinaryOp::Ge, 5, false)),
        TokKind::Plus => Some((BinaryOp::Add, 6, false)),
        TokKind::Minus => Some((BinaryOp::Sub, 6, false)),
        TokKind::Star => Some((BinaryOp::Mul, 7, false)),
        TokKind::Slash => Some((BinaryOp::Div, 7, false)),
        TokKind::Percent => Some((BinaryOp::Rem, 7, false)),
        _ => None,
    }
}

/// Parses untyped `ptc-js/v1` source text without unbounded Rust stack recursion.
pub fn parse_program(src: &str) -> Result<Program, PtcDiagnostic> {
    let tokens = lex_script(src)?;
    let mut parser = Parser::new(tokens);
    parser.parse_program_iterative()
}
