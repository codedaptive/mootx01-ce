//! `EstateRegistry`'s PostgreSQL constructors.

use std::sync::Arc;

use persistence_kit::redact_postgres_secrets;

use crate::dispatch::wall_now;

use super::{open_postgres_estate, EstateOpening, EstateRegistry};

impl EstateRegistry {
    /// Construct a registry with one PostgreSQL-backed default estate at `conn_str`.
    ///
    /// `conn_str` must be a libpq-compatible connection string (e.g.
    /// `"postgresql://user:pass@host/db"`). The open connects before the store
    /// is built: it classifies the database (`classify_postgres_estate`), so an
    /// unreachable database is an open error.
    ///
    /// Pool defaults: `pool_size=10`,
    /// `connection_timeout_secs=5.0`, `idle_timeout_secs=300.0`.
    ///
    /// **Semantic recall lanes (BM25 + vector) are wired** after `coord.open` by
    /// building a `PostgresStorage` on the same connection string and registering
    /// a `Corpus` and `VectorStore` with the coordinator. The `PostgresStorage`
    /// handle uses the same pool defaults. A new database (no tables) is given
    /// the current layout; an existing estate goes through the migration chain.
    ///
    /// `owner` identifies the estate in log messages and audit records; use
    /// `DEFAULT_OWNER` (`"aria-mcp-default"`) for the production default estate.
    ///
    /// # Errors
    ///
    /// Returns `Err(String)` with a human-readable message if the
    /// classification fails or refuses the database (tables but no estate
    /// ledger), if `PostgresDrawerStore` construction fails (malformed
    /// connection string, etc.) or if semantic-recall wiring fails. Under the frozen
    /// posture it returns `FROZEN_POSTGRES_OPEN_REFUSED` before the store is
    /// built or any connection is made.
    pub fn new_postgres(conn_str: &str, owner: &str) -> Result<Self, String> {
        // Boundary clock read: the store's open instant, and migration and recall wiring.
        let now_millis = wall_now();
        // Charters seeded, no federation — the posture every caller of this
        // constructor keeps. A host that knows its catalog record calls
        // `new_postgres_with` instead.
        Self::open_postgres(conn_str, owner, EstateOpening { federate: false, seed_charters: true, ..EstateOpening::TRANSIENT }, now_millis)
            .map_err(|message| redact_postgres_secrets(&message, conn_str))
    }

    /// Open a PostgreSQL estate with the opening its catalog record decides
    /// (`EstateOpening::for_record`): charter seeding for a registered estate,
    /// none for a transient one. Twin of `new_sqlite_with`.
    pub fn new_postgres_with(
        conn_str: &str,
        owner: &str,
        opening: EstateOpening,
    ) -> Result<Self, String> {
        // Boundary clock read: the store's open instant, and migration and recall wiring.
        let now_millis = wall_now();
        Self::open_postgres(conn_str, owner, opening, now_millis)
            .map_err(|message| redact_postgres_secrets(&message, conn_str))
    }

    /// The open behind `new_postgres` and `new_postgres_with`, using the supplied
    /// instant as the store's open instant and for migration and recall wiring.
    /// Charter seeding reads its own clock.
    /// Its errors may name the connection
    /// string, so both public callers scrub them before they return.
    fn open_postgres(
        conn_str: &str,
        owner: &str,
        opening: EstateOpening,
        now_millis: i64,
    ) -> Result<Self, String> {
        let coord = Arc::new(std::sync::Mutex::new(Self::coordinator()));
        coord.lock().unwrap().set_runtime_accounting_context(Some(crate::runtime_accounting::context()));
        coord.lock().unwrap().set_encoder_compute_units(opening.encoder_compute_units);
        let default_estate = open_postgres_estate(&coord, conn_str, owner, opening, now_millis)?;
        Ok(Self::assemble(default_estate))
    }
}
