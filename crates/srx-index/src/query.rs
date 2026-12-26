//! Bounded flat `{{query ...}}` compiler and read-only SQLite executor (`design/outliner.md` §3).
//!
//! Accepts at most `2` joins, `16` clauses, `2 KiB` input, and `1,000` rows.
//! Rejects `#+BEGIN_QUERY` Datalog blocks and Clojure `:view` lambdas in `v0.1.0`.

use crate::graph::{next_graph_rev, trust_rank_val};
use crate::store::SqliteSearchIndex;
use crate::types::IndexError;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};
use srx_proto::{
    GraphQueryDiagnostic, GraphQueryResp, GraphQueryRow, MAX_CLIENT_INLINE_PAGE_BYTES,
};
use std::time::Duration;

/// Maximum accepted raw query expression length (`2 KiB`).
pub const MAX_QUERY_BYTES: usize = 2 * 1024;
/// Maximum predicate clauses permitted in one flat query.
pub const MAX_QUERY_CLAUSES: usize = 16;
/// Maximum rows returned by one query execution.
pub const MAX_QUERY_ROWS: usize = 1_000;
/// Maximum SQL joins permitted in a `v0.1.0` flat query.
pub const QUERY_MAX_JOINS: usize = 2;
/// SQLite VM step budget interval for progress handler enforcement.
const PROGRESS_STEP_INTERVAL: i32 = 5_000;
/// Maximum progress handler ticks before aborting a query.
const MAX_PROGRESS_TICKS: u32 = 40;

/// Single allowlisted predicate inside a flat query plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryClause {
    Page(String),
    Tag(String),
    Task(String),
    Priority(u8),
    HasProperty(String),
    PropertyEq {
        key: String,
        value: String,
    },
    Between {
        field: String,
        start: String,
        end: String,
    },
}

/// Logical combinator for flat query clauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryLogic {
    And,
    Or,
    Not,
}

/// Parsed bounded flat query plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryPlan {
    pub logic: QueryLogic,
    pub clauses: Vec<QueryClause>,
    pub join_count: usize,
}

fn diag(code: &str, message: impl Into<String>) -> GraphQueryDiagnostic {
    GraphQueryDiagnostic {
        code: code.to_owned(),
        message: message.into(),
    }
}

/// Parses a bounded `{{query ...}}` expression without executing any code.
pub fn parse_flat_query(raw: &str) -> Result<QueryPlan, GraphQueryDiagnostic> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(diag("QUERY_EMPTY", "query expression must not be empty"));
    }
    if trimmed.len() > MAX_QUERY_BYTES {
        return Err(diag(
            "QUERY_TOO_LARGE",
            format!("query exceeds {MAX_QUERY_BYTES} bytes"),
        ));
    }
    let upper = trimmed.to_ascii_uppercase();
    if upper.contains("#+BEGIN_QUERY") {
        return Err(diag(
            "DATALOG_DEFERRED",
            "#+BEGIN_QUERY stratified Datalog is deferred to v0.2.0; use flat {{query ...}}",
        ));
    }
    if trimmed.contains(":view") {
        return Err(diag(
            "VIEW_LAMBDA_FORBIDDEN",
            "Clojure :view lambdas are rejected in Sharbh",
        ));
    }

    let inner = trimmed
        .strip_prefix("{{query")
        .and_then(|s| s.strip_suffix("}}"))
        .unwrap_or(trimmed)
        .trim();

    let atoms = extract_sexp_clauses(inner)?;
    if atoms.is_empty() {
        return Err(diag("QUERY_EMPTY", "query contains no predicate clauses"));
    }
    if atoms.len() > MAX_QUERY_CLAUSES {
        return Err(diag(
            "QUERY_TOO_MANY_CLAUSES",
            format!("query exceeds {MAX_QUERY_CLAUSES} clauses"),
        ));
    }

    let (logic, clause_strs) = if atoms.len() == 1 {
        if let Some(rest) = atoms[0].strip_prefix("and ") {
            (QueryLogic::And, extract_sexp_clauses(rest)?)
        } else if let Some(rest) = atoms[0].strip_prefix("or ") {
            (QueryLogic::Or, extract_sexp_clauses(rest)?)
        } else if let Some(rest) = atoms[0].strip_prefix("not ") {
            (QueryLogic::Not, extract_sexp_clauses(rest)?)
        } else {
            (QueryLogic::And, atoms)
        }
    } else {
        (QueryLogic::And, atoms)
    };

    if clause_strs.is_empty() || clause_strs.len() > MAX_QUERY_CLAUSES {
        return Err(diag(
            "QUERY_CLAUSE_COUNT",
            format!("query clause count must be within 1..={MAX_QUERY_CLAUSES}"),
        ));
    }

    let mut clauses = Vec::with_capacity(clause_strs.len());
    let mut needs_links_join = false;
    let mut needs_props_join = false;

    for raw_clause in clause_strs {
        let parsed = parse_single_clause(&raw_clause)?;
        match parsed {
            QueryClause::Tag(_) => needs_links_join = true,
            QueryClause::HasProperty(_) | QueryClause::PropertyEq { .. } => {
                needs_props_join = true;
            }
            QueryClause::Page(_)
            | QueryClause::Task(_)
            | QueryClause::Priority(_)
            | QueryClause::Between { .. } => {}
        }
        clauses.push(parsed);
    }

    let join_count = usize::from(needs_links_join) + usize::from(needs_props_join);
    if join_count > QUERY_MAX_JOINS {
        return Err(diag(
            "QUERY_TOO_MANY_JOINS",
            format!("flat query exceeds {QUERY_MAX_JOINS} joins"),
        ));
    }

    Ok(QueryPlan {
        logic,
        clauses,
        join_count,
    })
}

fn extract_sexp_clauses(input: &str) -> Result<Vec<String>, GraphQueryDiagnostic> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = None;
    for (idx, ch) in input.char_indices() {
        match ch {
            '(' => {
                if depth == 0 {
                    start = Some(idx + 1);
                }
                depth += 1;
            }
            ')' => {
                if depth == 0 {
                    return Err(diag("QUERY_SYNTAX", "unmatched ')' in query"));
                }
                depth -= 1;
                if depth == 0
                    && let Some(s) = start.take()
                {
                    let inner = input[s..idx].trim();
                    if !inner.is_empty() {
                        out.push(inner.to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(diag("QUERY_SYNTAX", "unclosed '(' in query"));
    }
    Ok(out)
}

fn parse_single_clause(raw: &str) -> Result<QueryClause, GraphQueryDiagnostic> {
    let parts: Vec<&str> = raw.split_whitespace().collect();
    let Some((&head, args)) = parts.split_first() else {
        return Err(diag("QUERY_SYNTAX", "empty predicate clause"));
    };
    match head {
        "page" if args.len() == 1 => Ok(QueryClause::Page(args[0].to_ascii_lowercase())),
        "tag" if args.len() == 1 => Ok(QueryClause::Tag(args[0].to_ascii_lowercase())),
        "task" if args.len() == 1 => Ok(QueryClause::Task(args[0].to_ascii_uppercase())),
        "priority" if args.len() == 1 => {
            let p = match args[0].to_ascii_uppercase().as_str() {
                "A" | "1" => 1,
                "B" | "2" => 2,
                "C" | "3" => 3,
                _ => {
                    return Err(diag(
                        "QUERY_BAD_PRIORITY",
                        format!("unsupported priority '{}'", args[0]),
                    ));
                }
            };
            Ok(QueryClause::Priority(p))
        }
        "has-property" if args.len() == 1 => {
            Ok(QueryClause::HasProperty(args[0].to_ascii_lowercase()))
        }
        "property" if args.len() == 2 => Ok(QueryClause::PropertyEq {
            key: args[0].to_ascii_lowercase(),
            value: args[1..].join(" "),
        }),
        "between" if args.len() == 3 => Ok(QueryClause::Between {
            field: args[0].to_ascii_lowercase(),
            start: args[1].to_owned(),
            end: args[2].to_owned(),
        }),
        _ => Err(diag(
            "QUERY_UNSUPPORTED_PREDICATE",
            format!("unsupported predicate '{head}' in flat query"),
        )),
    }
}

fn is_allowed_table(name: &str) -> bool {
    matches!(
        name,
        "graph_pages" | "graph_blocks" | "graph_links" | "graph_props" | "doc_fts" | "doc_chunks"
    )
}

pub(crate) fn attach_readonly_guards(conn: &mut Connection) -> Result<(), IndexError> {
    attach_readonly_guards_inner(conn, false)
}

pub(crate) fn attach_readonly_guards_recursive(conn: &mut Connection) -> Result<(), IndexError> {
    attach_readonly_guards_inner(conn, true)
}

fn attach_readonly_guards_inner(
    conn: &mut Connection,
    allow_recursive: bool,
) -> Result<(), IndexError> {
    let mut ticks = 0u32;
    conn.progress_handler(
        PROGRESS_STEP_INTERVAL,
        Some(move || {
            ticks = ticks.saturating_add(1);
            ticks > MAX_PROGRESS_TICKS
        }),
    )
    .map_err(storage_err)?;
    conn.authorizer(Some(move |ctx: AuthContext<'_>| match ctx.action {
        AuthAction::Select | AuthAction::Function { .. } => Authorization::Allow,
        AuthAction::Recursive if allow_recursive => Authorization::Allow,
        AuthAction::Read { table_name, .. } if is_allowed_table(table_name) => Authorization::Allow,
        AuthAction::Pragma { pragma_name, .. }
            if pragma_name.eq_ignore_ascii_case("query_only")
                || pragma_name.eq_ignore_ascii_case("temp_store") =>
        {
            Authorization::Allow
        }
        _ => Authorization::Deny,
    }))
    .map_err(storage_err)?;
    let _ = conn.busy_timeout(Duration::from_millis(2000));
    Ok(())
}

pub(crate) fn clear_readonly_guards(conn: &mut Connection) {
    let _ = conn.progress_handler(0, None::<fn() -> bool>);
    let _ = conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
}

/// Executes a flat `{{query ...}}` using parameterized SQL on a read-only guarded connection.
pub fn execute_flat_query(
    idx: &SqliteSearchIndex,
    vault_id: &[u8; 32],
    query_expr: &str,
    limit: u32,
) -> Result<GraphQueryResp, IndexError> {
    let rev = next_graph_rev(idx, vault_id)?;
    let plan = match parse_flat_query(query_expr) {
        Ok(p) => p,
        Err(diagnostic) => {
            return Ok(GraphQueryResp {
                graph_rev: rev,
                rows: Vec::new(),
                next_cursor: None,
                has_more: false,
                cas_overflow_digest: None,
                diagnostic: Some(diagnostic),
            });
        }
    };

    let row_cap = usize::try_from(limit.clamp(1, u32::try_from(MAX_QUERY_ROWS).unwrap_or(1_000)))
        .unwrap_or(100);
    let mut sql = String::from(
        "SELECT p.slug, p.rel_path, b.ord, b.body_redacted, b.task_state, b.priority, b.due_ns, b.trust_rank
         FROM graph_blocks b
         JOIN graph_pages p ON p.page_id = b.page_id
         WHERE b.vault_id = ?1",
    );
    let mut bind: Vec<Value> = vec![Value::Blob(vault_id.to_vec())];
    let mut predicates: Vec<String> = Vec::with_capacity(plan.clauses.len());

    for clause in &plan.clauses {
        match clause {
            QueryClause::Page(slug) => {
                bind.push(Value::Text(slug.clone()));
                predicates.push(format!("p.slug = ?{}", bind.len()));
            }
            QueryClause::Tag(tag) => {
                bind.push(Value::Blob(vault_id.to_vec()));
                let v_idx = bind.len();
                bind.push(Value::Text(tag.clone()));
                let t_idx = bind.len();
                predicates.push(format!(
                    "EXISTS (SELECT 1 FROM graph_links l WHERE l.vault_id = ?{v_idx} AND l.src_block_id = b.block_id AND l.dst_kind = 'tag' AND l.dst_key = ?{t_idx})"
                ));
            }
            QueryClause::Task(state) => {
                bind.push(Value::Text(state.clone()));
                predicates.push(format!("b.task_state = ?{}", bind.len()));
            }
            QueryClause::Priority(prio) => {
                bind.push(Value::Integer(i64::from(*prio)));
                predicates.push(format!("b.priority = ?{}", bind.len()));
            }
            QueryClause::HasProperty(key) => {
                bind.push(Value::Blob(vault_id.to_vec()));
                let v_idx = bind.len();
                bind.push(Value::Text(key.clone()));
                let k_idx = bind.len();
                predicates.push(format!(
                    "EXISTS (SELECT 1 FROM graph_props pr WHERE pr.vault_id = ?{v_idx} AND pr.block_id = b.block_id AND pr.prop_key = ?{k_idx})"
                ));
            }
            QueryClause::PropertyEq { key, value } => {
                bind.push(Value::Blob(vault_id.to_vec()));
                let v_idx = bind.len();
                bind.push(Value::Text(key.clone()));
                let k_idx = bind.len();
                bind.push(Value::Text(value.clone()));
                let val_idx = bind.len();
                predicates.push(format!(
                    "EXISTS (SELECT 1 FROM graph_props pr WHERE pr.vault_id = ?{v_idx} AND pr.block_id = b.block_id AND pr.prop_key = ?{k_idx} AND pr.text_val = ?{val_idx})"
                ));
            }
            QueryClause::Between { field, start, end } => {
                if field == "priority" {
                    let (Ok(lo), Ok(hi)) = (start.parse::<i64>(), end.parse::<i64>()) else {
                        return Ok(GraphQueryResp {
                            graph_rev: rev,
                            rows: Vec::new(),
                            next_cursor: None,
                            has_more: false,
                            cas_overflow_digest: None,
                            diagnostic: Some(diag(
                                "QUERY_BAD_RANGE",
                                "between priority expects integer bounds",
                            )),
                        });
                    };
                    bind.push(Value::Integer(lo));
                    let lo_idx = bind.len();
                    bind.push(Value::Integer(hi));
                    let hi_idx = bind.len();
                    predicates.push(format!("b.priority BETWEEN ?{lo_idx} AND ?{hi_idx}"));
                } else {
                    bind.push(Value::Blob(vault_id.to_vec()));
                    let v_idx = bind.len();
                    bind.push(Value::Text(field.clone()));
                    let k_idx = bind.len();
                    bind.push(Value::Text(start.clone()));
                    let lo_idx = bind.len();
                    bind.push(Value::Text(end.clone()));
                    let hi_idx = bind.len();
                    predicates.push(format!(
                        "EXISTS (SELECT 1 FROM graph_props pr WHERE pr.vault_id = ?{v_idx} AND pr.block_id = b.block_id AND pr.prop_key = ?{k_idx} AND pr.text_val BETWEEN ?{lo_idx} AND ?{hi_idx})"
                    ));
                }
            }
        }
    }

    let joiner = match plan.logic {
        QueryLogic::And => " AND ",
        QueryLogic::Or => " OR ",
        QueryLogic::Not => " AND NOT ",
    };
    if matches!(plan.logic, QueryLogic::Not) {
        sql.push_str(" AND NOT (");
        sql.push_str(&predicates.join(" OR "));
        sql.push(')');
    } else if !predicates.is_empty() {
        sql.push_str(" AND (");
        sql.push_str(&predicates.join(joiner));
        sql.push(')');
    }
    sql.push_str(" ORDER BY p.slug ASC, b.ord ASC LIMIT 1001");

    let ro_conn = idx.open_readonly_query_conn()?;
    let run_on = |conn: &mut Connection| -> Result<GraphQueryResp, IndexError> {
        attach_readonly_guards(conn)?;
        let res = (|| -> Result<GraphQueryResp, IndexError> {
            let mut stmt = conn.prepare(&sql).map_err(storage_err)?;
            let mapped = stmt
                .query_map(params_from_iter(bind.iter()), |r| {
                    Ok(GraphQueryRow {
                        slug: r.get(0)?,
                        rel_path: r.get(1)?,
                        ord: u32::try_from(r.get::<_, i64>(2)?).unwrap_or(0),
                        body_redacted: r.get(3)?,
                        task_state: r.get(4)?,
                        priority: r
                            .get::<_, Option<i64>>(5)?
                            .and_then(|v| u8::try_from(v).ok()),
                        due_ns: r.get(6)?,
                        trust_rank: trust_rank_val(r.get(7)?),
                    })
                })
                .map_err(storage_err)?;

            let mut rows = Vec::new();
            let mut bytes = 0usize;
            let mut has_more = false;
            for item in mapped {
                let row = item.map_err(storage_err)?;
                let est = row.slug.len() + row.rel_path.len() + row.body_redacted.len() + 64;
                if rows.len() >= row_cap || bytes.saturating_add(est) > MAX_CLIENT_INLINE_PAGE_BYTES
                {
                    has_more = true;
                    break;
                }
                bytes = bytes.saturating_add(est);
                rows.push(row);
            }
            Ok(GraphQueryResp {
                graph_rev: rev,
                rows,
                next_cursor: None,
                has_more,
                cas_overflow_digest: None,
                diagnostic: None,
            })
        })();
        clear_readonly_guards(conn);
        res
    };

    if let Some(mut conn) = ro_conn {
        run_on(&mut conn)
    } else {
        let mut conn = idx.lock_conn()?;
        let _ = conn.execute_batch("PRAGMA query_only = ON;");
        let out = run_on(&mut conn);
        let _ = conn.execute_batch("PRAGMA query_only = OFF;");
        out
    }
}

fn storage_err(e: rusqlite::Error) -> IndexError {
    IndexError::Storage {
        detail: e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::index_vault_text;
    use srx_onnx::OfflineEmbedder;
    use srx_proto::TrustRank;
    use std::sync::Arc;

    #[test]
    fn rejects_begin_query_and_clojure_view_lambdas() {
        let d1 = parse_flat_query("#+BEGIN_QUERY {:query [:find ?b]}").err();
        assert_eq!(
            d1.as_ref().map(|d| d.code.as_str()),
            Some("DATALOG_DEFERRED")
        );
        let d2 = parse_flat_query("{{query (and (task TODO) (:view (fn [])))}}").err();
        assert_eq!(
            d2.as_ref().map(|d| d.code.as_str()),
            Some("VIEW_LAMBDA_FORBIDDEN")
        );
    }

    #[test]
    fn flat_query_filters_tasks_tags_properties_and_blocks_sql_injection() {
        let idx = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("in-memory index: {e}"));
        let vault = [5u8; 32];
        let _ = index_vault_text(
            &idx,
            &vault,
            "journals/2026_12_26.md",
            true,
            "- TODO [#A] Ship parser #core\n  owner:: sarvex\n- DONE Old task #core\n",
            10,
            [1u8; 32],
            TrustRank::OperatorSigned,
        );
        let res = execute_flat_query(&idx, &vault, "{{query (and (task TODO) (tag core))}}", 50)
            .unwrap_or_else(|e| panic!("query: {e}"));
        assert!(res.diagnostic.is_none());
        assert_eq!(res.rows.len(), 1);
        assert!(res.rows[0].body_redacted.contains("Ship parser"));

        let prop_res = execute_flat_query(&idx, &vault, "{{query (property owner sarvex)}}", 50)
            .unwrap_or_else(|e| panic!("prop query: {e}"));
        assert_eq!(prop_res.rows.len(), 1);

        let inj = execute_flat_query(
            &idx,
            &vault,
            "{{query (property owner \"' OR 1=1 --\")}}",
            50,
        )
        .unwrap_or_else(|e| panic!("injection query: {e}"));
        assert_eq!(inj.rows.len(), 0);
    }
}
