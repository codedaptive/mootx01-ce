//! `open_postgres_estate`: the PostgreSQL estate-level open body.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::server::redact_postgres_url;

use super::{
    classify_postgres_estate, describe_admission_refusal, lock_coordinator, seed_wings_non_fatal, wire_or_close,
    wire_postgres_semantic_recall, EstateOpening, EstateStorageBackend, OpenEstate, FROZEN_POSTGRES_OPEN_REFUSED,
};

/// Opens the PostgreSQL estate at `conn_str` in `coord`. An error here may name
/// the connection string, so every caller scrubs it with
/// `redact_postgres_secrets` before it leaves the registry.
pub(super) fn open_postgres_estate(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    conn_str: &str,
    owner: &str,
    opening: EstateOpening,
    now_millis: i64,
) -> Result<OpenEstate, String> {
    // Refused before the store is built: the open writes the schema,
    // manifest defaults and recall migrations. See
    // `FROZEN_POSTGRES_OPEN_REFUSED`.
    if crate::estate_posture::EstatePosture::from_process_environment().is_frozen() {
        return Err(FROZEN_POSTGRES_OPEN_REFUSED.to_string());
    }
    // Classified before the store is built: the store's first open creates the
    // estate ledger, after which a new database cannot be told from an
    // initialized one.
    let new_database = classify_postgres_estate(conn_str)?;
    let store: Arc<dyn DrawerStore> = Arc::new(
        PostgresDrawerStore::from_connection_string(conn_str, now_millis, None).map_err(|e| {
            format!("aria-mcp: cannot open PostgreSQL estate at {}: {e}", redact_postgres_url(conn_str))
        })?,
    );
    // The estate id is the manifest `estate_uuid`: DrawerStoreCore writes
    // it on the first open of the database and reads it back on every
    // reopen, so it is stable across sessions.
    let estate_id = {
        let manifest = store
            .read_manifest()
            .map_err(|e| format!("aria-mcp: cannot read estate manifest from postgres: {e}"))?;
        uuid::Uuid::parse_str(&manifest.estate_uuid).map_err(|e| {
            format!("aria-mcp: manifest estate_uuid is not a valid UUID (postgres): {e}")
        })?
    };
    let handle = lock_coordinator(coord)?
        .open_with_federation(
            Arc::clone(&store), OwnerCredentials::new(owner), 0, 100, opening.federate)
        .map_err(|e| format!("aria-mcp: cannot admit the PostgreSQL estate: {}", describe_admission_refusal(&e)))?;
    wire_or_close(coord, &handle, || {
        // The create-time default runs on every open, not only a new
        // database's: the span encoder becomes the recall stage of an estate
        // that names no provider; an estate that already names one is left
        // alone.
        lock_coordinator(coord)?
            .provision_default_encoder_if_absent(&handle)
            .map_err(|e| format!("aria-mcp: default encoder provisioning failed (postgres): {e:?}"))?;
        // Wire semantic recall lanes — same policy as the SQLite open.
        // Uses a separate PostgresStorage handle on the same connection string.
        wire_postgres_semantic_recall(conn_str, &handle, coord, new_database, now_millis)
            .map_err(|e| format!("aria-mcp: cannot wire semantic recall for postgres: {e}"))
    })?;
    if opening.seed_charters {
        // Idempotently seed the seven default wings. Non-fatal: seeding
        // failure logs and continues — the estate is open and functional.
        // Same gate as the SQLite and in-memory opens: the record's
        // kind decides charters, never the backend.
        seed_wings_non_fatal(coord, &handle, "postgres", Some(conn_str));
    }
    Ok(OpenEstate {
        coord: Arc::clone(coord),
        handle,
        estate_name: estate_id.to_string(),
        estate_id,
        store,
        backend: EstateStorageBackend::Postgresql,
    })
}
