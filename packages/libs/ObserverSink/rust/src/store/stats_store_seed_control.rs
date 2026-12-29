//! `StatsStore::seed_control_if_absent`: insert a control row only when its key is
//! absent, race-safe across handles (SPEC §4.3).

use std::collections::BTreeMap;

use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate, TypedValue};

use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Insert a control row only if no row with that key already exists.
    ///
    /// Seed-if-absent primitive: inserts only when the row is missing. An existing
    /// operator-set value (e.g. monitoring=1) is preserved across re-opens. Returns
    /// `true` when the row was inserted by this call, `false` when it already existed;
    /// `open()` uses this to tell a fresh estate from an existing one.
    ///
    /// Concurrency: moot-mgr and ResidentDaemon (both ports) and moot-bridge (Swift)
    /// open the same store file, so another handle can seed the same key between this
    /// check and this insert. The existence check and the insert therefore run in one
    /// `BEGIN IMMEDIATE` transaction: the write lock is taken before the check and held
    /// through the insert. A lost race keeps the existing row and returns `false`; it
    /// is not an error, and this function never surfaces a duplicate-key error. The
    /// read before the transaction is a fast path only: a key already present returns
    /// `false` without opening a transaction.
    pub(super) fn seed_control_if_absent(
        &self,
        key: &str,
        value: &str,
    ) -> Result<bool, persistence_kit::StorageError> {
        let rs = self.storage.row_store();
        let predicate = StoragePredicate::Eq(
            Column {
                table: StatsStoreSchema::CONTROL_TABLE.to_string(),
                name: StatsStoreSchema::KEY_COLUMN.to_string(),
            },
            TypedValue::Text(key.to_string()),
        );
        let existing = rs.query(
            StatsStoreSchema::CONTROL_TABLE,
            Some(&predicate),
            &[],
            Some(1),
            None,
        )?;
        if !existing.is_empty() {
            return Ok(false);
        }
        // Test seam: the race window between the existence check above and the
        // transaction below. Test builds and the `test-seams` feature only; see the
        // `seed_hook` field. It runs before the transaction opens: a second handle
        // inserting inside BEGIN IMMEDIATE would wait on busy_timeout and fail.
        #[cfg(any(test, feature = "test-seams"))]
        if let Some(hook) = &self.seed_hook {
            hook(key);
        }
        let mut inserted = false;
        self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            // Re-check under the write lock. A row another handle wrote after the
            // fast-path read above is seen here, and the insert is skipped.
            let tx_rs = tx.row_store();
            let present = tx_rs.query(
                StatsStoreSchema::CONTROL_TABLE,
                Some(&predicate),
                &[],
                Some(1),
                None,
            )?;
            if !present.is_empty() {
                return Ok(());
            }
            let mut row = BTreeMap::new();
            row.insert(
                StatsStoreSchema::KEY_COLUMN.to_string(),
                TypedValue::Text(key.to_string()),
            );
            row.insert(
                StatsStoreSchema::CONTROL_VALUE_COLUMN.to_string(),
                TypedValue::Text(value.to_string()),
            );
            tx_rs.insert(StatsStoreSchema::CONTROL_TABLE, row)?;
            inserted = true;
            Ok(())
        })?;
        Ok(inserted)
    }
}
