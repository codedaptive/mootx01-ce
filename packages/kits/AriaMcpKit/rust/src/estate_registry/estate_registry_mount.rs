//! `EstateRegistry::open_mount`: one more estate opened as a mount.

use persistence_kit::redact_postgres_secrets;

use crate::dispatch::wall_now;
use crate::server::redact_postgres_url;

use super::{
    close_after_failed_open, create_open_config, new_inmemory_store, open_inmemory_estate, open_postgres_estate,
    open_sqlite_estate, require_config_posture, require_refreshable_manifest, EstateRegistry, OpenEstate, DEFAULT_OWNER,
};

impl EstateRegistry {
    /// Opens one more estate into this registry's shared coordinator, as a
    /// mount: the estate is served by its own `EstateHost`, not routed to by
    /// the tool surface.
    ///
    /// An existing SQLite estate is refused
    /// unless its stamp is the current estate format,
    /// before the store opens and before any migration write (a mount is not a
    /// maintenance open, so an
    /// unstamped or older estate needs `mootx01 upgrade`). The order is posture,
    /// then directory, then stamp, so the posture reason wins over the stamp refusal;
    /// a PostgreSQL open
    /// is refused when frozen and its errors never carry the connection
    /// string or password, and an in-memory estate is opened as the record's
    /// `EstateOpening` decides. The estate-level open body is the one the
    /// default estate uses (`open_sqlite_estate`, `open_postgres_estate`,
    /// `open_inmemory_estate`), so a mount and the default cannot drift.
    ///
    /// What the open does NOT do, because the default's open already did it
    /// for the whole coordinator: set the runtime accounting context, the
    /// encoder compute units or the model directory resolver (all
    /// coordinator-wide), and install recall settings (a coordinator-wide slot
    /// that points at the default estate).
    ///
    /// The mount is deliberately not entered in `extras`. `extras` is the set
    /// of estates a tool call can name through `estate_id`; a mount is not
    /// addressable from the wire, so a call naming one is refused exactly as
    /// a call naming an unknown estate. The returned `OpenEstate` is the
    /// caller's only reference: hand it to an `EstateHost`.
    ///
    /// # Errors
    ///
    /// An operator-facing message when the estate cannot be opened. Never
    /// panics, including on a poisoned coordinator lock. On an error after
    /// the coordinator admitted the estate, the estate is closed again, so a
    /// failed mount leaves nothing open.
    ///
    /// Outside the frozen posture, a SQLite mount whose `estate.json` the
    /// manifest read would refuse (a foreign name, unreadable or malformed data) is refused
    /// before the estate directory, the database or an identity key is created
    /// (`require_refreshable_manifest`, R-301, the check the refresh runs again after
    /// the open), with the same text. A
    /// failure after the store has opened (admission, recall wiring, the refresh
    /// itself) closes the estate but leaves the files the open created.
    pub fn open_mount(&self, estate: crate::server::RuntimeEstate) -> Result<OpenEstate, String> {
        use crate::server::{refresh_sqlite_manifest, sqlite_estate_path, RuntimeEstate};
        match estate {
            RuntimeEstate::Sqlite { record, opening, encryption_config } => {
                let now_millis = wall_now();
                let pending = require_config_posture(&record, &encryption_config)?;
                let frozen = crate::estate_posture::EstatePosture::from_process_environment().is_frozen();
                require_refreshable_manifest(&record, pending, frozen)?;
                let path_text = sqlite_estate_path(&record, frozen)?;
                let open_config = create_open_config(
                    &record.database_path(), encryption_config.clone(), opening.install_key_backup.as_ref(), frozen)?;
                eprintln!("aria-mcp: opening mounted SQLite estate at {path_text:?}");
                let (opened, _chain_report, _) = open_sqlite_estate(
                    &self.coord, &path_text, DEFAULT_OWNER, opening, open_config, false, now_millis)?;
                if let Err(message) = refresh_sqlite_manifest(&record, &encryption_config, frozen, false) {
                    close_after_failed_open(&self.coord, &opened.handle);
                    return Err(message);
                }
                eprintln!("aria-mcp: mounted SQLite estate ready at {path_text:?}");
                Ok(opened)
            }
            RuntimeEstate::Postgresql { connection_string, opening } => {
                // Boundary clock read: the store's open instant, and migration and recall wiring.
                let now_millis = wall_now();
                eprintln!(
                    "aria-mcp: opening mounted PostgreSQL estate at {}",
                    redact_postgres_url(&connection_string)
                );
                let opened = open_postgres_estate(&self.coord, &connection_string, DEFAULT_OWNER, opening, now_millis)
                    .map_err(|message| redact_postgres_secrets(&message, &connection_string))?;
                eprintln!("aria-mcp: mounted PostgreSQL estate ready");
                Ok(opened)
            }
            RuntimeEstate::InMemory { opening } => {
                eprintln!("aria-mcp: mounted in-memory estate — exists only for this process");
                let (store, new_database) = new_inmemory_store()?;
                open_inmemory_estate(&self.coord, store, new_database, opening)
            }
        }
    }
}
