// hydration/hydrated_estate.rs — the result of a hydration.

use std::sync::Arc;

use locus_kit::{drawer_store::DrawerStore, estate::Estate};
use persistence_kit::storage::Storage;
use crate::audit::UnifiedAuditLog;
use crate::matrix::MatrixTier;
/// Result of a hydration: the Estate, its UnifiedAuditLog, and its MatrixTier.
pub struct HydratedEstate {
    pub estate: Estate,
    /// The already-opened store retained for GLK's public recall coordinator.
    pub recall_store: Arc<dyn DrawerStore>,
    pub unified_log: UnifiedAuditLog,
    pub matrix_tier: MatrixTier,
    /// The in-memory storage the hydrated estate runs on. Retained so the
    /// coordinator can register it in `storages[handle]` exactly as `coord.open`
    /// does — `Estate::open` moves the `DrawerStore` Arc, so this is the only
    /// surviving handle to the backing storage after open.
    pub storage: Arc<dyn Storage>,
}
