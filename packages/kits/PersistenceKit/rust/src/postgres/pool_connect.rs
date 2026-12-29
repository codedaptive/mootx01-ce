//! Connection setup helpers: the connection-string parse, the TLS connector and the estate schema.

use super::*;

pub(super) fn parse_connection_string(conn_str: &str) -> StorageResult<postgres::Config> {
    conn_str.parse::<postgres::Config>().map_err(|e| {
        let cause = std::error::Error::source(&e)
            .map(|c| c.to_string())
            .unwrap_or_else(|| "not parseable".to_string());
        let cause = match cause.as_str() {
            text if text.starts_with("unexpected character") => "unexpected character",
            text if text.starts_with("unknown option") => "unknown option",
            text => text,
        };
        StorageError::InvalidConfiguration { reason: format!("invalid connection string: {cause}") }
    })
}

// ── TLS transport helpers ──────────────────────────────────────────────────

/// Build a default TLS connector backed by the platform TLS stack.
///
/// Uses `native_tls::TlsConnector::builder().build()`, which delegates to:
/// - Security.framework on macOS / iOS
/// - SChannel on Windows
/// - OpenSSL (system-installed) on Linux
///
/// Certificate verification is enabled by default (the platform trust store
/// is used). For custom CAs or mutual TLS, extend the builder before calling
/// `build()`. The connector is intentionally constructed here — one place,
/// easy to extend — rather than at each call site.
pub(super) fn build_tls_connector() -> StorageResult<MakeTlsConnector> {
    let connector = NativeTlsConnector::builder()
        .build()
        .map_err(|e| StorageError::InvalidConfiguration {
            reason: format!("failed to build TLS connector (native-tls): {e}"),
        })?;
    Ok(MakeTlsConnector::new(connector))
}

// The effective sslmode is computed by postgres_tls::effective_sslmode as
// max(env_rank, dsn_rank), and it returns the rewritten connection string. The env
// var may raise the sslmode above the DSN's value but may never lower it. See
// postgres_tls/effective_sslmode.rs for the full implementation and
// postgres_tls/ssl_mode_rank.rs for the SslModeRank ordering.

/// Make sure the estate schema exists in the connected database.
///
/// Checks `pg_namespace` first and creates the schema only when it is
/// absent: a role that may not CREATE on the database can still open an
/// estate whose schema already exists. `CREATE SCHEMA IF NOT EXISTS` is not
/// atomic against a concurrent open of the same database — the loser can
/// still raise `unique_violation` (23505, on `pg_namespace_nspname_index`) or
/// `duplicate_schema` (42P06). Either means the schema now exists, which is
/// the outcome wanted, so both are success here.
///
/// The pool runs this on its new connections until one succeeds
/// (`PoolState::schema_ready`), not inside `Storage::open`: a storage's
/// dataset store and row/blob/audit stores are usable without `open`, and
/// each needs the schema to exist before its first DDL.
pub(super) fn ensure_estate_schema(client: &mut Client, schema: &str) -> StorageResult<()> {
    let exists = client
        .query_opt("SELECT 1 FROM pg_namespace WHERE nspname = $1", &[&schema])
        .map_err(|e| StorageError::BackendError {
            underlying: format!("schema setup: {}", pg_err_text(&e)),
        })?
        .is_some();
    if exists {
        return Ok(());
    }
    match client.batch_execute(&format!("CREATE SCHEMA IF NOT EXISTS {}", quote_identifier(schema))) {
        Ok(()) => Ok(()),
        Err(e) if is_concurrent_schema_creation(e.code()) => Ok(()),
        Err(e) => Err(StorageError::BackendError {
            underlying: format!("schema setup: {}", pg_err_text(&e)),
        }),
    }
}

/// True for the two SQLSTATEs a concurrent creator of the same schema
/// causes: 23505 (`unique_violation`) and 42P06 (`duplicate_schema`). Any
/// other code, or none, is a real failure. Pinned by
/// `concurrent_schema_creation_tolerates_only_23505_and_42p06`.
pub(super) fn is_concurrent_schema_creation(code: Option<&SqlState>) -> bool {
    matches!(code, Some(c) if *c == SqlState::UNIQUE_VIOLATION || *c == SqlState::DUPLICATE_SCHEMA)
}
