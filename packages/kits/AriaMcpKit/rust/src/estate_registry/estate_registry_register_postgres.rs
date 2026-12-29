//! `EstateRegistry::register_postgres`: an additional PostgreSQL estate.

use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::redact_postgres_secrets;
use uuid::Uuid;

use crate::dispatch::wall_now;
use crate::server::redact_postgres_url;

use super::{
    classify_postgres_estate, describe_admission_refusal, lock_coordinator, wire_or_close,
    wire_postgres_semantic_recall, EstateRegistry, EstateStorageBackend, OpenEstate, FROZEN_POSTGRES_OPEN_REFUSED,
};

impl EstateRegistry {
    /// Register an additional PostgreSQL-backed estate at `conn_str`.
    /// Returns the estate's UUID.
    ///
    /// Same open as `new_postgres`: the classification before the store is built
    /// and the same pool defaults. **Semantic recall lanes are wired** — same policy as `new_postgres`.
    /// Returns `Err(String)` on a classification failure or refusal, construction failure, semantic-recall wiring failure,
    /// or when the coordinator refuses the open, and
    /// `FROZEN_POSTGRES_OPEN_REFUSED` under the frozen posture.
    pub fn register_postgres(&mut self, conn_str: &str, owner: &str) -> Result<Uuid, String> {
        // Boundary clock read: the store's open instant, and migration and recall wiring.
        let now_millis = wall_now();
        self.open_additional_postgres(conn_str, owner, now_millis)
            .map_err(|message| redact_postgres_secrets(&message, conn_str))
    }

    /// The open behind `register_postgres`. Its errors may name the connection
    /// string, so `register_postgres` scrubs them before they return.
    fn open_additional_postgres(&mut self, conn_str: &str, owner: &str, now_millis: i64) -> Result<Uuid, String> {
        if crate::estate_posture::EstatePosture::from_process_environment().is_frozen() {
            return Err(FROZEN_POSTGRES_OPEN_REFUSED.to_string());
        }
        let new_database = classify_postgres_estate(conn_str)?;
        let store: Arc<dyn DrawerStore> = Arc::new(
            PostgresDrawerStore::from_connection_string(conn_str, now_millis, None).map_err(|e| {
                format!("aria-mcp: cannot open PostgreSQL estate at {}: {e}", redact_postgres_url(conn_str))
            })?,
        );
        let estate_id = {
            let manifest = store
                .read_manifest()
                .map_err(|e| format!("aria-mcp: cannot read estate manifest from postgres: {e}"))?;
            Uuid::parse_str(&manifest.estate_uuid).map_err(|e| {
                format!("aria-mcp: manifest estate_uuid is not a valid UUID (postgres): {e}")
            })?
        };
        let handle = lock_coordinator(&self.coord)?
            .open(Arc::clone(&store), OwnerCredentials::new(owner), 0, 100)
            .map_err(|e| format!("aria-mcp: cannot admit the additional PostgreSQL estate: {}", describe_admission_refusal(&e)))?;
        wire_or_close(&self.coord, &handle, || {
            if new_database.is_some() {
                lock_coordinator(&self.coord)?
                    .provision_default_encoder_if_absent(&handle)
                    .map_err(|e| format!("aria-mcp: default encoder provisioning failed (postgres): {e:?}"))?;
            }
            wire_postgres_semantic_recall(conn_str, &handle, &self.coord, new_database, now_millis)
                .map_err(|e| format!("aria-mcp: cannot wire semantic recall for postgres: {e}"))
        })?;
        let estate = OpenEstate {
            coord: Arc::clone(&self.coord),
            handle,
            estate_name: estate_id.to_string(),
            estate_id,
            store,
            backend: EstateStorageBackend::Postgresql,
        };
        self.extras.insert(estate_id, estate);
        Ok(estate_id)
    }
}
