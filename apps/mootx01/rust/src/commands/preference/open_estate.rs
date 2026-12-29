//! commands/preference/open_estate.rs — open one estate for the life of the command.

use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::OpenEstate;
use crate::commands::wall_now_millis::wall_now_millis;

/// Open the estate at `path` through the substrate's real entry point:
/// `SqliteDrawerStore` → `EstateCoordinator::open`. The command is not the
/// estate's real owner; the substrate validates only that the owner
/// identifier is non-empty, so the sentinel credential is sufficient.
pub(crate) fn open_estate(path: &Path) -> Result<OpenEstate, String> {
    // The wall clock is read once here, at the command boundary; nothing
    // below this line calls the clock.
    let now = wall_now_millis();
    let sqlite_store = SqliteDrawerStore::from_path(&path.display().to_string(), now, None, 5.0)
        .map_err(|e| format!("could not open estate '{}': {e:?}", path.display()))?;
    let store: Arc<dyn DrawerStore> = Arc::new(sqlite_store);
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(store, OwnerCredentials::new("mootx01-preference"), 0, 100)
        .map_err(|e| format!("could not open estate '{}': {e:?}", path.display()))?;
    Ok(OpenEstate { coordinator, handle })
}
