//! `wire_sqlite_semantic_recall`: the SQLite semantic recall wiring.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::NewEstateDatabase;
use genius_locus_kit_migrations::{MigrationChainExt, MigrationChainReport};
use persistence_kit::storage::Storage;

use super::{lock_coordinator, wire_glk};

pub(super) fn wire_sqlite_semantic_recall(
    path: &str,
    shared_storage: Arc<dyn Storage>,
    handle: &EstateHandle,
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    preserve_v2_frozen_configuration: bool,
    new_database: Option<NewEstateDatabase>,
    now_millis: i64,
) -> Result<MigrationChainReport, String> {
    let chain_report = match (preserve_v2_frozen_configuration, new_database) {
        (false, Some(new_database)) => lock_coordinator(coord)?.create_current_layout(handle, new_database, now_millis),
        _ => Ok(MigrationChainReport::default()),
    }
    .map_err(|error| format!("estate migration chain for {path:?}: {error}"))?;
    wire_glk(handle, coord, shared_storage, now_millis, preserve_v2_frozen_configuration)?;
    Ok(chain_report)
}
