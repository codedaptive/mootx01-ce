use std::sync::Arc;

use persistence_kit::storage::Storage;

/// A separate backing storage for `EstateCoordinator::provision` (Corpus and
/// VectorStore), with its new-database token when it is new.
#[derive(Clone)]
pub struct EstateBackingStorage {
    pub storage: Arc<dyn Storage>,
    /// The token for `storage`'s database, or None for a backing that already
    /// holds a current estate, or a new PostgreSQL or InMemory database, which
    /// `provision` reads with `classify`.
    pub new_database: Option<crate::estate_database_classifier::NewEstateDatabase>,
}
