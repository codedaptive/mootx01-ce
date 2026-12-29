//! `wire_postgres_semantic_recall`: the PostgreSQL semantic recall wiring.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::NewEstateDatabase;
use genius_locus_kit_migrations::MigrationChainExt;
use persistence_kit::postgres::PostgresStorage;
use persistence_kit::redact_postgres_secrets;
use persistence_kit::storage::Storage;

use crate::server::redact_postgres_url;

use super::{lock_coordinator, postgres_storage_configuration, wire_glk};

pub(super) fn wire_postgres_semantic_recall(
    conn_str: &str,
    handle: &EstateHandle,
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    new_database: Option<NewEstateDatabase>,
    now_millis: i64,
) -> Result<(), String> {
    wire_postgres_lanes(conn_str, handle, coord, new_database, now_millis)
        .map_err(|message| redact_postgres_secrets(&message, conn_str))
}

fn wire_postgres_lanes(
    conn_str: &str,
    handle: &EstateHandle,
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    new_database: Option<NewEstateDatabase>,
    now_millis: i64,
) -> Result<(), String> {
    let storage: Arc<dyn Storage> = Arc::new(
        PostgresStorage::new(postgres_storage_configuration(conn_str))
            .map_err(|e| format!("PostgresStorage for semantic recall at {}: {e}", redact_postgres_url(conn_str)))?,
    );
    if let Some(new_database) = new_database {
        lock_coordinator(coord)?
            .create_current_layout(handle, new_database, now_millis)
            .map_err(|error| format!("estate migration chain: {error}"))?;
    }
    wire_glk(handle, coord, storage, now_millis, false)
}
