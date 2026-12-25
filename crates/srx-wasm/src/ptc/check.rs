//! Iterative static analyzer and literal capability extractor for `ptc-js/v1`.

use crate::ptc::ast::{
    ArrayItem, ArrowBody, AssignTarget, Expr, ExprKind, ObjItem, Pat, Program, Stmt,
};
use crate::ptc::lex::Span;
use crate::ptc::limits::{
    MAX_AST_DEPTH, MAX_PTC_CAPABILITY_NAME_BYTES, MAX_PTC_DECLARED_CAPABILITIES,
    scrubbed_diagnostic,
};
use srx_proto::ptc::{PtcDiagCode, PtcDiagnostic};
use std::collections::{BTreeMap, BTreeSet};

const BANNED_GLOBALS: &[&str] = &[
    "eval",
    "Function",
    "require",
    "import",
    "export",
    "fetch",
    "fs",
    "process",
    "globalThis",
    "window",
    "self",
    "setTimeout",
    "setInterval",
    "Proxy",
    "Reflect",
    "WebAssembly",
    "Date",
    "RegExp",
    "Symbol",
    "BigInt",
    "Error",
    "Buffer",
];

/// Validated program paired with its sorted unique static capability list.
#[derive(Clone, Debug)]
pub struct CheckedProgram {
    pub program: Program,
    pub declared_capabilities: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
struct BindingInfo {
    is_const: bool,
    arrow_depth: usize,
}

fn diag(
    code: PtcDiagCode,
    span: Span,
    msg: impl Into<String>,
    hint: impl Into<String>,
) -> PtcDiagnostic {
    scrubbed_diagnostic(code, span.line, span.col, span.len.max(1), msg, hint, false)
}

fn is_valid_tool_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= MAX_PTC_CAPABILITY_NAME_BYTES
        && !name
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
}

fn bind_pat_iterative(
    pat: &Pat,
    is_const: bool,
    arrow_depth: usize,
    scope: &mut BTreeMap<String, BindingInfo>,
) -> Result<(), PtcDiagnostic> {
    let mut stack = vec![(pat, 0usize)];
    while let Some((node, d)) = stack.pop() {
        if d > MAX_AST_DEPTH {
            return Err(diag(
                PtcDiagCode::E001UnsupportedSyntax,
                Span::ZERO,
                "destructuring pattern nesting exceeds max depth",
                "Flatten the destructuring pattern.",
            ));
        }
        match node {
            Pat::Ident(name, span) => {
                if BANNED_GLOBALS.contains(&name.as_str()) {
                    return Err(diag(
                        PtcDiagCode::E001UnsupportedSyntax,
                        *span,
                        format!("cannot bind banned global name '{name}'"),
                        "Choose a different variable name.",
                    ));
                }
                scope.insert(
                    name.clone(),
                    BindingInfo {
                        is_const,
                        arrow_depth,
                    },
                );
            }
            Pat::Array(items, _) => {
                for item in items {
                    stack.push((item, d + 1));
                }
            }
            Pat::Object(entries, _) => {
                for (_, p) in entries {
                    stack.push((p, d + 1));
                }
            }
        }
    }
    Ok(())
}

/// Checks whether `expr` is a direct `tools.call("literal", args?)` call expression.
pub(crate) fn extract_tools_call_literal(expr: &Expr) -> Result<Option<&str>, PtcDiagnostic> {
    match &expr.kind {
        ExprKind::AwaitToolCall { tool_expr, .. } => match &tool_expr.kind {
            ExprKind::Str(name) => Ok(Some(name.as_str())),
            _ => Err(diag(
                PtcDiagCode::E002DynamicToolLookup,
                tool_expr.span,
                "tools.call requires a string literal tool name",
                "Replace the dynamic expression with a literal tool name string.",
            )),
        },
        ExprKind::Call { callee, args } => {
            if let ExprKind::Member {
                obj,
                prop,
                optional: false,
            } = &callee.kind
                && matches!(&obj.kind, ExprKind::Ident(n) if n == "tools")
                && prop == "call"
            {
                let Some(ArrayItem::Elem(first)) = args.first() else {
                    return Err(diag(
                        PtcDiagCode::E002DynamicToolLookup,
                        expr.span,
                        "tools.call requires a string literal tool name",
                        "Pass a string literal as the first argument to tools.call.",
                    ));
                };
                if let ExprKind::Str(name) = &first.kind {
                    return Ok(Some(name.as_str()));
                }
                return Err(diag(
                    PtcDiagCode::E002DynamicToolLookup,
                    first.span,
                    "dynamic tool name is forbidden in tools.call",
                    "Use a static string literal tool name.",
                ));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

fn validate_and_record_tool(
    name: &str,
    span: Span,
    allowed_tool_names: Option<&[String]>,
    caps: &mut BTreeSet<String>,
) -> Result<(), PtcDiagnostic> {
    if !is_valid_tool_name(name) {
        return Err(diag(
            PtcDiagCode::E002DynamicToolLookup,
            span,
            format!("invalid tool name '{name}'"),
            "Use a valid literal tool name without control characters.",
        ));
    }
    if let Some(allowed) = allowed_tool_names
        && !allowed.is_empty()
        && !allowed.iter().any(|a| a == name)
    {
        return Err(diag(
            PtcDiagCode::E003UnknownTool,
            span,
            format!("unknown tool '{name}'"),
            "Call search_tools to inspect available tool names in this session.",
        ));
    }
    caps.insert(name.to_owned());
    if caps.len() > MAX_PTC_DECLARED_CAPABILITIES {
        return Err(diag(
            PtcDiagCode::E006UndeclaredCapability,
            span,
            format!("script references more than {MAX_PTC_DECLARED_CAPABILITIES} unique tools"),
            "Split the script into smaller batches referencing at most 64 unique tools.",
        ));
    }
    Ok(())
}

enum Task<'a> {
    Stmt(&'a Stmt),
    Expr(&'a Expr),
    PushScope,
    PopScope,
    EnterLoop,
    ExitLoop,
    EnterArrow,
    ExitArrow,
    BindPat { pat: &'a Pat, is_const: bool },
    BindCatch(&'a str),
}

/// Performs iterative static safety, scope, and capability checks on a parsed program.
pub fn check_program(
    program: Program,
    allowed_tool_names: Option<&[String]>,
    max_parallel_fanout: u32,
) -> Result<CheckedProgram, PtcDiagnostic> {
    let mut caps = BTreeSet::new();
    let mut scopes: Vec<BTreeMap<String, BindingInfo>> = vec![BTreeMap::new()];
    let mut loop_depth = 0usize;
    let mut arrow_depth = 0usize;

    let mut work: Vec<Task<'_>> = Vec::new();
    for stmt in program.stmts.iter().rev() {
        work.push(Task::Stmt(stmt));
    }

    while let Some(task) = work.pop() {
        match task {
            Task::PushScope => {
                scopes.push(BTreeMap::new());
            }
            Task::PopScope => {
                let _ = scopes.pop();
            }
            Task::EnterLoop => loop_depth += 1,
            Task::ExitLoop => loop_depth = loop_depth.saturating_sub(1),
            Task::EnterArrow => arrow_depth += 1,
            Task::ExitArrow => arrow_depth = arrow_depth.saturating_sub(1),
            Task::BindPat { pat, is_const } => {
                if let Some(cur) = scopes.last_mut() {
                    bind_pat_iterative(pat, is_const, arrow_depth, cur)?;
                }
            }
            Task::BindCatch(name) => {
                if let Some(cur) = scopes.last_mut() {
                    cur.insert(
                        name.to_owned(),
                        BindingInfo {
                            is_const: true,
                            arrow_depth,
                        },
                    );
                }
            }
            Task::Stmt(stmt) => match stmt {
                Stmt::ConstDecl { pat, init, .. } => {
                    work.push(Task::BindPat {
                        pat,
                        is_const: true,
                    });
                    work.push(Task::Expr(init));
                }
                Stmt::LetDecl { pat, init, .. } => {
                    work.push(Task::BindPat {
                        pat,
                        is_const: false,
                    });
                    work.push(Task::Expr(init));
                }
                Stmt::Assign { target, value, .. } => {
                    match target {
                        AssignTarget::Ident(name, span) => {
                            if let Some(info) = lookup_binding(&scopes, name) {
                                if info.is_const {
                                    return Err(diag(
                                        PtcDiagCode::E001UnsupportedSyntax,
                                        *span,
                                        format!("cannot reassign const binding '{name}'"),
                                        "Declare the variable with 'let' if it must change.",
                                    ));
                                }
                                if info.arrow_depth < arrow_depth {
                                    return Err(diag(
                                        PtcDiagCode::E001UnsupportedSyntax,
                                        *span,
                                        format!(
                                            "cannot mutate outer let binding '{name}' inside arrow function"
                                        ),
                                        "Arrow functions capture outer bindings read-only; return a new value or use reduce().",
                                    ));
                                }
                            } else {
                                return Err(diag(
                                    PtcDiagCode::E007UndefinedBinding,
                                    *span,
                                    format!("assignment to undeclared binding '{name}'"),
                                    "Declare the variable with 'let' before assigning to it.",
                                ));
                            }
                        }
                        AssignTarget::Member { obj, .. } => {
                            work.push(Task::Expr(obj));
                        }
                        AssignTarget::Index { obj, idx, .. } => {
                            work.push(Task::Expr(idx));
                            work.push(Task::Expr(obj));
                        }
                    }
                    work.push(Task::Expr(value));
                }
                Stmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    if !else_body.is_empty() {
                        work.push(Task::PopScope);
                        for s in else_body.iter().rev() {
                            work.push(Task::Stmt(s));
                        }
                        work.push(Task::PushScope);
                    }
                    work.push(Task::PopScope);
                    for s in then_body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    work.push(Task::PushScope);
                    work.push(Task::Expr(cond));
                }
                Stmt::ForOf {
                    is_const,
                    pat,
                    iter,
                    body,
                    ..
                } => {
                    work.push(Task::PopScope);
                    work.push(Task::ExitLoop);
                    for s in body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    work.push(Task::BindPat {
                        pat,
                        is_const: *is_const,
                    });
                    work.push(Task::EnterLoop);
                    work.push(Task::PushScope);
                    work.push(Task::Expr(iter));
                }
                Stmt::ForIdx {
                    init,
                    cond,
                    update,
                    body,
                    ..
                } => {
                    work.push(Task::PopScope);
                    work.push(Task::ExitLoop);
                    if let Some(u) = update {
                        work.push(Task::Stmt(u));
                    }
                    for s in body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    work.push(Task::EnterLoop);
                    if let Some(c) = cond {
                        work.push(Task::Expr(c));
                    }
                    if let Some(i) = init {
                        work.push(Task::Stmt(i));
                    }
                    work.push(Task::PushScope);
                }
                Stmt::While { cond, body, .. } => {
                    work.push(Task::PopScope);
                    work.push(Task::ExitLoop);
                    for s in body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    work.push(Task::EnterLoop);
                    work.push(Task::PushScope);
                    work.push(Task::Expr(cond));
                }
                Stmt::Break(span) => {
                    if loop_depth == 0 {
                        return Err(diag(
                            PtcDiagCode::E001UnsupportedSyntax,
                            *span,
                            "'break' is only valid inside a loop",
                            "Remove 'break' or place it inside for/while.",
                        ));
                    }
                }
                Stmt::Continue(span) => {
                    if loop_depth == 0 {
                        return Err(diag(
                            PtcDiagCode::E001UnsupportedSyntax,
                            *span,
                            "'continue' is only valid inside a loop",
                            "Remove 'continue' or place it inside for/while.",
                        ));
                    }
                }
                Stmt::Return { value, .. } => {
                    if let Some(v) = value {
                        work.push(Task::Expr(v));
                    }
                }
                Stmt::TryCatch {
                    try_body,
                    catch_ident,
                    catch_body,
                    ..
                } => {
                    work.push(Task::PopScope);
                    for s in catch_body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    if let Some(name) = catch_ident {
                        if BANNED_GLOBALS.contains(&name.as_str()) {
                            return Err(diag(
                                PtcDiagCode::E001UnsupportedSyntax,
                                Span::ZERO,
                                format!("cannot bind banned global name '{name}'"),
                                "Use a different catch variable name.",
                            ));
                        }
                        work.push(Task::BindCatch(name.as_str()));
                    }
                    work.push(Task::PushScope);
                    work.push(Task::PopScope);
                    for s in try_body.iter().rev() {
                        work.push(Task::Stmt(s));
                    }
                    work.push(Task::PushScope);
                }
                Stmt::ExprStmt { expr, .. } => {
                    work.push(Task::Expr(expr));
                }
            },
            Task::Expr(expr) => match &expr.kind {
                ExprKind::Null
                | ExprKind::Undefined
                | ExprKind::Bool(_)
                | ExprKind::Number(_)
                | ExprKind::Str(_) => {}
                ExprKind::Ident(name) => {
                    if BANNED_GLOBALS.contains(&name.as_str()) {
                        return Err(diag(
                            PtcDiagCode::E001UnsupportedSyntax,
                            expr.span,
                            format!("global '{name}' is forbidden in ptc-js/v1"),
                            "Use only pure JS helpers and await tools.call(...).",
                        ));
                    }
                }
                ExprKind::Template { exprs, .. } => {
                    for e in exprs.iter().rev() {
                        work.push(Task::Expr(e));
                    }
                }
                ExprKind::Array(items) => {
                    for item in items.iter().rev() {
                        let e = match item {
                            ArrayItem::Elem(e) | ArrayItem::Spread(e) => e,
                        };
                        work.push(Task::Expr(e));
                    }
                }
                ExprKind::Object(items) => {
                    for item in items.iter().rev() {
                        let e = match item {
                            ObjItem::Prop { val, .. } | ObjItem::Spread(val) => val,
                        };
                        work.push(Task::Expr(e));
                    }
                }
                ExprKind::Arrow { params, body } => {
                    work.push(Task::ExitArrow);
                    work.push(Task::PopScope);
                    match body {
                        ArrowBody::Expr(e) => work.push(Task::Expr(e)),
                        ArrowBody::Block(stmts) => {
                            for s in stmts.iter().rev() {
                                work.push(Task::Stmt(s));
                            }
                        }
                    }
                    for p in params.iter().rev() {
                        work.push(Task::BindPat {
                            pat: p,
                            is_const: true,
                        });
                    }
                    work.push(Task::PushScope);
                    work.push(Task::EnterArrow);
                }
                ExprKind::Unary { operand, .. } => {
                    work.push(Task::Expr(operand));
                }
                ExprKind::Binary { left, right, .. } => {
                    work.push(Task::Expr(right));
                    work.push(Task::Expr(left));
                }
                ExprKind::Ternary {
                    cond,
                    then_expr,
                    else_expr,
                } => {
                    work.push(Task::Expr(else_expr));
                    work.push(Task::Expr(then_expr));
                    work.push(Task::Expr(cond));
                }
                ExprKind::Member { obj, prop, .. } => {
                    if let ExprKind::Ident(name) = &obj.kind {
                        if name == "tools" && prop != "call" {
                            return Err(diag(
                                PtcDiagCode::E002DynamicToolLookup,
                                expr.span,
                                format!("unsupported tools member 'tools.{prop}'"),
                                "Use await tools.call(\"literal_tool_name\", args).",
                            ));
                        }
                        if name == "Math" && prop == "random" {
                            return Err(diag(
                                PtcDiagCode::E001UnsupportedSyntax,
                                expr.span,
                                "Math.random is forbidden in deterministic ptc-js/v1",
                                "Remove non-deterministic random calls.",
                            ));
                        }
                        if name == "console" && prop != "log" {
                            return Err(diag(
                                PtcDiagCode::E001UnsupportedSyntax,
                                expr.span,
                                format!("console.{prop} is forbidden; only console.log is allowed"),
                                "Use log(...) or console.log(...).",
                            ));
                        }
                    }
                    work.push(Task::Expr(obj));
                }
                ExprKind::Index { obj, idx, .. } => {
                    if matches!(&obj.kind, ExprKind::Ident(name) if name == "tools") {
                        return Err(diag(
                            PtcDiagCode::E002DynamicToolLookup,
                            expr.span,
                            "dynamic tools[expr] lookup is forbidden",
                            "Use await tools.call(\"literal_tool_name\", args).",
                        ));
                    }
                    work.push(Task::Expr(idx));
                    work.push(Task::Expr(obj));
                }
                ExprKind::Call { callee, args } => {
                    if let ExprKind::Member { obj, prop, .. } = &callee.kind
                        && matches!(&obj.kind, ExprKind::Ident(name) if name == "tools")
                        && prop == "call"
                    {
                        return Err(diag(
                            PtcDiagCode::E001UnsupportedSyntax,
                            expr.span,
                            "tools.call(...) must be awaited directly or passed inside Promise.all",
                            "Add 'await' before tools.call(\"name\", args).",
                        ));
                    }
                    for a in args.iter().rev() {
                        let e = match a {
                            ArrayItem::Elem(e) | ArrayItem::Spread(e) => e,
                        };
                        work.push(Task::Expr(e));
                    }
                    work.push(Task::Expr(callee));
                }
                ExprKind::AwaitToolCall {
                    tool_expr,
                    args_expr,
                } => {
                    let ExprKind::Str(name) = &tool_expr.kind else {
                        return Err(diag(
                            PtcDiagCode::E002DynamicToolLookup,
                            tool_expr.span,
                            "tools.call requires a string literal tool name",
                            "Pass a string literal like tools.call(\"read_file\", { path: \"a.rs\" }).",
                        ));
                    };
                    validate_and_record_tool(name, tool_expr.span, allowed_tool_names, &mut caps)?;
                    if let Some(a) = args_expr {
                        work.push(Task::Expr(a));
                    }
                }
                ExprKind::AwaitPromiseAllArray { items } => {
                    if items.len() > max_parallel_fanout as usize {
                        return Err(diag(
                            PtcDiagCode::E005MixedPromiseAll,
                            expr.span,
                            format!(
                                "Promise.all batch size {} exceeds max_parallel_fanout {max_parallel_fanout}",
                                items.len()
                            ),
                            "Split the Promise.all wave into chunks of at most max_parallel_fanout calls.",
                        ));
                    }
                    for item in items {
                        let Some(name) = extract_tools_call_literal(item)? else {
                            return Err(diag(
                                PtcDiagCode::E005MixedPromiseAll,
                                item.span,
                                "every element in Promise.all([...]) must be tools.call(\"literal\", args)",
                                "Remove non-tool expressions from Promise.all([...]).",
                            ));
                        };
                        validate_and_record_tool(name, item.span, allowed_tool_names, &mut caps)?;
                        if let ExprKind::Call { args, .. } = &item.kind
                            && let Some(ArrayItem::Elem(a)) = args.get(1)
                        {
                            work.push(Task::Expr(a));
                        } else if let ExprKind::AwaitToolCall {
                            args_expr: Some(a), ..
                        } = &item.kind
                        {
                            work.push(Task::Expr(a));
                        }
                    }
                }
                ExprKind::AwaitPromiseAllMap { iter, param, body } => {
                    let body_expr = match body {
                        ArrowBody::Expr(e) => e.as_ref(),
                        ArrowBody::Block(stmts) => {
                            if stmts.len() == 1
                                && let Stmt::Return { value: Some(e), .. } = &stmts[0]
                            {
                                e
                            } else {
                                return Err(diag(
                                    PtcDiagCode::E005MixedPromiseAll,
                                    expr.span,
                                    "Promise.all(items.map(...)) body must return a single tools.call(\"literal\", args)",
                                    "Use items.map(x => tools.call(\"read_file\", { path: x })).",
                                ));
                            }
                        }
                    };
                    let Some(name) = extract_tools_call_literal(body_expr)? else {
                        return Err(diag(
                            PtcDiagCode::E005MixedPromiseAll,
                            body_expr.span,
                            "Promise.all(items.map(...)) body must be tools.call(\"literal\", args)",
                            "Return a static tools.call(\"name\", args) call from .map().",
                        ));
                    };
                    validate_and_record_tool(name, body_expr.span, allowed_tool_names, &mut caps)?;
                    work.push(Task::PopScope);
                    if let ExprKind::Call { args, .. } = &body_expr.kind
                        && let Some(ArrayItem::Elem(a)) = args.get(1)
                    {
                        work.push(Task::Expr(a));
                    } else if let ExprKind::AwaitToolCall {
                        args_expr: Some(a), ..
                    } = &body_expr.kind
                    {
                        work.push(Task::Expr(a));
                    }
                    work.push(Task::BindPat {
                        pat: param,
                        is_const: true,
                    });
                    work.push(Task::PushScope);
                    work.push(Task::Expr(iter));
                }
            },
        }
    }

    Ok(CheckedProgram {
        program,
        declared_capabilities: caps.into_iter().collect(),
    })
}

fn lookup_binding(scopes: &[BTreeMap<String, BindingInfo>], name: &str) -> Option<BindingInfo> {
    for scope in scopes.iter().rev() {
        if let Some(info) = scope.get(name) {
            return Some(*info);
        }
    }
    None
}
