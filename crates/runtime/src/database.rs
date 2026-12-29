//! Each operation owns its connection. Batches and migrations commit once.
//! Parameters are JSON arrays. Never interpolate user values into SQL.
use super::*;
use crate::{
    formats::{Rows, json},
    standard::{Answer, BAD, RANGE, string},
    systems::{LIMIT, texts},
};
use Data::{Array, Bool, Int, Text};
use jaba_catalog::Operation::{self, *};
use rusqlite::{
    Batch, Connection, OpenFlags, Statement,
    fallible_iterator::FallibleIterator,
    hooks::{AuthAction, AuthContext, Authorization},
    limits::Limit,
    params_from_iter,
    types::Value as Sql,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, String>;
fn error(e: rusqlite::Error) -> String {
    format!("SQLite — {e}")
}
fn bind(s: &str) -> Result<Vec<Sql>> {
    let Value::Array(values) = json(s)? else {
        return Err("SQL — لړۍ وليکه".into());
    };
    values
        .into_iter()
        .map(|v| {
            Ok(match v {
                Value::Null => Sql::Null,
                Value::String(s) => Sql::Text(s),
                Value::Bool(b) => Sql::Integer(b.into()),
                Value::Number(n) if n.is_i64() => Sql::Integer(n.as_i64().ok_or(RANGE)?),
                Value::Number(n) if n.is_f64() => Sql::Real(n.as_f64().ok_or(RANGE)?),
                _ => return Err(format!("SQL — {BAD}")),
            })
        })
        .collect()
}
fn open(path: &str, query: bool) -> Result<Connection> {
    if path.is_empty() {
        return Err(BAD.into());
    }
    let flags = if query {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
    };
    let db = Connection::open_with_flags(path, flags).map_err(error)?;
    db.busy_timeout(Duration::from_secs(2)).map_err(error)?;
    db.pragma_update(None, "foreign_keys", true)
        .map_err(error)?;
    db.set_limit(Limit::SQLITE_LIMIT_LENGTH, LIMIT as i32)
        .map_err(error)?;
    db.set_limit(Limit::SQLITE_LIMIT_SQL_LENGTH, 1024 * 1024)
        .map_err(error)?;
    db.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)
        .map_err(error)?;
    let start = Instant::now();
    db.progress_handler(
        10000,
        Some(move || start.elapsed() > Duration::from_secs(10)),
    );
    Ok(db)
}
fn single<'a>(db: &'a Connection, sql: &str) -> Result<Statement<'a>> {
    let mut batch = Batch::new(db, sql);
    let stmt = batch.next().map_err(error)?.ok_or(BAD)?;
    if batch.next().map_err(error)?.is_some() {
        return Err("SQL — يوه جمله وليکه".into());
    }
    Ok(stmt)
}
fn policy(ctx: AuthContext<'_>) -> Authorization {
    match ctx.action {
        AuthAction::Transaction { .. }
        | AuthAction::Savepoint { .. }
        | AuthAction::Attach { .. }
        | AuthAction::Detach { .. }
        | AuthAction::Pragma { .. } => Authorization::Deny,
        _ => Authorization::Allow,
    }
}
fn query(db: &Connection, sql: &str, params: &str, limit: i64) -> Answer {
    db.authorizer(Some(policy));
    let mut stmt = single(db, sql)?;
    if !stmt.readonly() || stmt.column_count() == 0 {
        return Err("SQL — SELECT وليکه".into());
    }
    let names: Vec<_> = stmt.column_names().into_iter().map(str::to_owned).collect();
    if names.iter().collect::<BTreeSet<_>>().len() != names.len() {
        return Err("SQL — تکراري نوم".into());
    }
    let mut out = Rows::new(limit)?;
    let mut rows = stmt.query(params_from_iter(bind(params)?)).map_err(error)?;
    while let Some(row) = rows.next().map_err(error)? {
        let mut record = serde_json::Map::new();
        for (i, name) in names.iter().enumerate() {
            let value = match row.get::<_, Sql>(i).map_err(error)? {
                Sql::Integer(n) => Value::from(n),
                Sql::Real(n) if n.is_finite() => Value::from(n),
                Sql::Text(s) => Value::String(s),
                Sql::Null => Value::Null,
                _ => return Err(format!("SQL «{name}» — {BAD}")),
            };
            record.insert(name.clone(), value);
        }
        out.push(Value::Object(record).to_string())?
    }
    Ok(out.finish())
}
fn change(db: &Connection, sql: &str, rows: Vec<&str>) -> Answer {
    if rows.len() > 65536 {
        return Err(RANGE.into());
    }
    let mut stmt = single(db, sql)?;
    if stmt.column_count() != 0 {
        return Err("SQL — د قطارونو دپاره ولټوه وکاروه".into());
    }
    let mut count = 0;
    for (i, row) in rows.into_iter().enumerate() {
        let changed = bind(row)
            .and_then(|params| stmt.execute(params_from_iter(params)).map_err(error))
            .map_err(|e| format!("SQL قطار {} — {e}", i + 1))?;
        count += changed as i64;
    }
    Ok(Int(count))
}
fn request(path: &str, op: Operation, args: &[Data]) -> Answer {
    let mut db = open(path, op == SqlQuery)?;
    if let (SqlQuery, [Text(sql), Text(params), Int(n)]) = (op, args) {
        return query(&db, sql, params, *n);
    }
    let tx = db.transaction().map_err(error)?;
    let migrate = if let (SqlMigrate, [Int(version), Array(steps)]) = (op, args) {
        let current: i64 = tx
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(error)?;
        if *version <= 0 || *version > i32::MAX as i64 || steps.is_empty() {
            return Err(RANGE.into());
        }
        if *version <= current {
            return Ok(Bool(false));
        }
        if *version != current + 1 {
            return Err(format!("SQL — نسخه {}", current + 1));
        }
        Some((*version, texts(steps)?))
    } else {
        None
    };
    tx.authorizer(Some(policy));
    let result = match (op, args) {
        (SqlExec, [Text(sql), Text(row)]) => change(&tx, sql, vec![row]),
        (SqlBatch, [Text(sql), Array(rows)]) => change(&tx, sql, texts(rows)?),
        (SqlMigrate, _) => migrate
            .as_ref()
            .ok_or_else(|| BAD.to_owned())
            .and_then(|(_, steps)| {
                for statement in steps {
                    change(&tx, statement, vec!["[]"])?;
                }
                Ok(Bool(true))
            }),
        _ => Err(BAD.into()),
    };
    // Restore transaction control before either commit or rollback on drop.
    tx.authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
    let value = result?;
    if let Some((version, _)) = migrate {
        tx.pragma_update(None, "user_version", version)
            .map_err(error)?
    }
    tx.commit().map_err(error)?;
    Ok(value)
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match args {
        [] if op == SqlVersion => Ok(string(rusqlite::version())),
        [Text(path), tail @ ..] => request(path, op, tail).map_err(|e| format!("«{path}» — {e}")),
        _ => Err(BAD.into()),
    }
}
