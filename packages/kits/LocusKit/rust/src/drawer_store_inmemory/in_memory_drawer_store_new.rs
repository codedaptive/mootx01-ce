//! `InMemoryDrawerStore`'s inherent impl: the constructors and the test-only storage accessor.
use super::*;

impl InMemoryDrawerStore {
    /// Open a new in-memory estate.
    ///
    /// Allocates an `InMemoryStorage` backend tagged with a fresh estate
    /// UUID, then delegates to `DrawerStoreCore::open_over` which opens the
    /// LocusKit schema and writes v1 manifest defaults.
    ///
    /// `now` seeds the `created_at` / `last_modified` manifest rows on
    /// first open.  `hlc` is an optional injected `HLCGenerator`, installed
    /// into the estate clock that the inbound seam and the upgrade backfills
    /// share (`estate_clock`); pass `None` to stamp from that clock
    /// as it stands, seeded with `now`.
    pub fn new(now: i64, hlc: Option<HLCGenerator>) -> Result<Self, LocusKitError> {
        let estate_id = Uuid::new_v4();
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(estate_id));
        let inner = DrawerStoreCore::open_over(storage, now, hlc, false)?;
        Ok(InMemoryDrawerStore { inner })
    }

    /// Open a new in-memory estate over an externally-supplied
    /// `InMemoryStorage`.
    ///
    /// Use this variant when you need to share a single `InMemoryStorage`
    /// across two `DrawerStoreCore` opens (e.g. to verify manifest
    /// idempotency across re-opens).  For all other in-memory construction
    /// sites, prefer `new(now, hlc)`.
    pub fn with_storage(
        storage: Arc<InMemoryStorage>,
        now: i64,
        hlc: Option<HLCGenerator>,
    ) -> Result<Self, LocusKitError> {
        let inner = DrawerStoreCore::open_over(storage as Arc<dyn Storage>, now, hlc, false)?;
        Ok(InMemoryDrawerStore { inner })
    }

    /// Open a new in-memory estate backed by an externally-supplied
    /// `Arc<dyn Storage>`.
    ///
    /// Available under `feature = "test-seams"` only. Needed by
    /// GeniusLocusKit tests that inject `FaultingStorage` (from
    /// persistence-kit's `test-support` module) to drive the fail-closed
    /// pre-read paths in `expunge` and `withdraw_kg_fact`. `with_storage`
    /// cannot be used for that purpose because it is typed to
    /// `Arc<InMemoryStorage>`, not `Arc<dyn Storage>`.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn with_dyn_storage(
        storage: Arc<dyn Storage>,
        now: i64,
        hlc: Option<HLCGenerator>,
    ) -> Result<Self, LocusKitError> {
        let inner = DrawerStoreCore::open_over(storage, now, hlc, false)?;
        Ok(InMemoryDrawerStore { inner })
    }

    /// Kit-internal accessor — the underlying persistence-kit `Storage`
    /// handle.  `#[cfg(test)]` only: used by this crate's unit tests that
    /// need to verify audit-log contents directly through the storage handle.
    #[cfg(test)]
    pub(crate) fn storage(&self) -> &Arc<dyn Storage> {
        &self.inner.storage
    }
}
