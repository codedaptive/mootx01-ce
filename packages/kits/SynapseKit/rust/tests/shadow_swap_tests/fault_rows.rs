//! `FaultRowStore`: a row store that fails or pauses on the hooks `FaultHooks` arms.

use super::*;

// ── Fault-injection infrastructure (interrupted_flip) ──────────────────

/// FaultRowStore: wraps a real `RowStore` and injects an error on the SECOND
/// `upsert` to the `vector_generations` table after the `armed` flag is set.
///
/// Used in `interrupted_flip` to simulate a mid-flip failure inside
/// `publish_shadow_generation`'s transaction (two-model flip). The injected
/// error triggers a transaction rollback, leaving BOTH models in the old
/// serving generation — the all-or-nothing guarantee. The test fails if the
/// flip is de-transactionalized (one commit per model): MODEL_A's row commits
/// before the fault fires, breaking the all-or-nothing assertion.
pub(super) struct FaultRowStore {
    pub(super) inner: Arc<dyn RowStore>,
    /// Set to `true` by the test before calling `publish_shadow_generation`.
    pub(super) armed: Arc<AtomicBool>,
    /// Counts upserts to `vector_generations` observed while armed. Shared
    /// by the storage-level fault and the one over each block's row store.
    pub(super) vgen_upsert_count: Arc<AtomicU64>,
    /// Test hooks, shared the same way.
    pub(super) hooks: Arc<FaultHooks>,
}

/// Callbacks a test installs on a `FaultRowStore`.
#[derive(Default)]
pub(super) struct FaultHooks {
    /// Runs just before the armed fault fails an upsert, while the flip's
    /// transaction is still open.
    pub(super) on_fault: std::sync::Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// Runs once, after the next whole-registry read (a `StoragePredicate::IsTrue`
    /// query on `vector_generations`) returns from the inner store and before
    /// its rows reach the caller.
    pub(super) after_registry_scan: std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

// Safety: RowStore requires Send + Sync.
// AtomicBool, AtomicU64, and Arc<dyn RowStore> are all Send + Sync.
unsafe impl Send for FaultRowStore {}
unsafe impl Sync for FaultRowStore {}

impl RowStore for FaultRowStore {
    fn insert(
        &self,
        table: &str,
        values: std::collections::BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: std::collections::BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        if table == "vector_generations" && self.armed.load(Ordering::Acquire) {
            // Count how many times we've seen a vector_generations upsert since arming.
            // Fail on the SECOND call — the two-model flip writes one row per model;
            // failing on #2 aborts the transaction mid-flip.
            let count = self.vgen_upsert_count.fetch_add(1, Ordering::AcqRel) + 1;
            if count >= 2 {
                if let Some(hook) = self.hooks.on_fault.lock().unwrap().as_ref() {
                    hook();
                }
                return Err(StorageError::BackendError {
                    underlying: "fault injection: mid-flip upsert failure \
                                 (interrupted_flip — proves flip is transactional)"
                        .to_string(),
                });
            }
        }
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: std::collections::BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self.inner.query(table, predicate, order_by, limit, offset)?;
        if table == "vector_generations" && matches!(predicate, Some(StoragePredicate::IsTrue)) {
            let hook = self.hooks.after_registry_scan.lock().unwrap().take();
            if let Some(hook) = hook {
                hook();
            }
        }
        Ok(rows)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}
