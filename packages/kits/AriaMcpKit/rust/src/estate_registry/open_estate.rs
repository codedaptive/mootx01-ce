//! `OpenEstate`: one opened estate in the registry.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use uuid::Uuid;

use super::EstateStorageBackend;

/// An opened estate in the registry: coordinator + handle + store triple.
///
/// The coordinator is the dispatch surface; the handle identifies which
/// estate within the coordinator to target for a given tool call. The store
/// is the same `Arc<dyn DrawerStore>` that was passed to `coord.open(...)` —
/// retained here so callers can reach the live estate's storage without
/// needing the coordinator lock for write access.
#[derive(Clone)]
pub struct OpenEstate {
    /// Shared coordinator — all estates registered on the same server
    /// share one coordinator so they can be cross-addressed by the
    /// federated lenses.
    pub coord: Arc<std::sync::Mutex<EstateCoordinator>>,
    pub handle: EstateHandle,
    pub estate_id: Uuid,
    /// Human-readable estate name. Defaults to the UUID string when no
    /// name is provided.
    pub estate_name: String,
    /// The live DrawerStore backing this estate. The same Arc is held by
    /// the coordinator internally; this clone lets callers (e.g. the vault and
    /// dataset tools, through `store.storage()`) reach the estate's storage
    /// directly without routing through the coordinator's MCP verb layer.
    pub store: Arc<dyn DrawerStore>,
    /// The backend THIS estate was opened on. Per entry, not per registry: a
    /// registry whose default is SQLite can carry a PostgreSQL or in-memory
    /// extra (`register_postgres`, `register_inmemory`), and
    /// `/api/admin/estates` must report each one for what it is.
    pub backend: EstateStorageBackend,
}
