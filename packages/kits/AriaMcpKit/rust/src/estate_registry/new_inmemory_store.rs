//! `new_inmemory_store`: a new in-memory estate store and its new-database token.

use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::NewEstateDatabase;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

use super::{estate_format_reason, INIT_NOW};

/// A new in-memory estate store and the classifier's proof that its storage is
/// new. The storage is built here and classified before the store opens on it,
/// so the token carries that storage's identity, the one the estate's migration
/// storage reports (`InMemoryDrawerStore::new` builds a storage of its own, which
/// no token could name). A fresh storage always classifies as new; any other
/// answer is an error, never a panic.
pub(super) fn new_inmemory_store() -> Result<(Arc<dyn DrawerStore>, NewEstateDatabase), String> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(&*storage) {
        Ok(EstateDatabaseState::New(new_database)) => new_database,
        Ok(state) => {
            return Err(format!("aria-mcp: cannot create the in-memory estate store: a fresh storage classified as {state:?}"));
        }
        Err(error) => {
            return Err(format!("aria-mcp: cannot create the in-memory estate store: {}", estate_format_reason(&error)));
        }
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, INIT_NOW, None)
            .map_err(|e| format!("aria-mcp: cannot create the in-memory estate store: {e:?}"))?,
    );
    Ok((store, new_database))
}
