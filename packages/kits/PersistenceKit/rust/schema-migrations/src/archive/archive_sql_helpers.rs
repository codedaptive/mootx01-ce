use postgres::Client;

use persistence_kit::ARCHIVE_SCHEMA_NAME;
use persistence_kit::schema_migrations_seam::pg_err_text;
use persistence_kit::{StorageError, StorageResult};

pub(super) fn name_taken(client: &mut Client, source: &str, candidate: &str) -> StorageResult<bool> {
    client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
                            WHERE n.nspname::text IN ($1, $2) AND c.relname::text = $3) \
                 OR EXISTS (SELECT 1 FROM pg_type t JOIN pg_namespace n ON n.oid = t.typnamespace \
                            WHERE n.nspname::text IN ($1, $2) AND t.typname::text IN ($3, '_' || $3))",
            &[&ARCHIVE_SCHEMA_NAME, &source, &candidate],
        )
        .map(|row| row.get(0))
        .map_err(|e| archive_err("name check", &e))
}

pub(super) fn alter_keyword(kind: &str) -> StorageResult<&'static str> {
    match kind {
        "r" | "p" => Ok("TABLE"),
        "f" => Ok("FOREIGN TABLE"),
        "v" => Ok("VIEW"),
        "m" => Ok("MATERIALIZED VIEW"),
        "S" => Ok("SEQUENCE"),
        "i" | "I" => Ok("INDEX"),
        other => Err(StorageError::BackendError {
            underlying: format!("archive: unexpected relkind {other}"),
        }),
    }
}

pub(super) fn archive_err(step: &str, e: &postgres::Error) -> StorageError {
    StorageError::BackendError {
        underlying: format!("archive: {step}: {}", pg_err_text(e)),
    }
}
