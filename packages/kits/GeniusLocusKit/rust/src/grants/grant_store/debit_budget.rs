// debit_budget.rs — GrantStore::debit_budget, the transactional read-then-write
// budget debit.

use std::collections::BTreeMap;
use uuid::Uuid;
use persistence_kit::types::{Column, StorageRow, TypedValue};

use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Debit the inference budget for a grant by `amount`, clamping to 0.0.
    ///
    /// The read-then-write pair runs inside a single storage transaction so
    /// concurrent calls cannot double-spend the same quantum:
    ///   1. Read and decode every copy of the grant inside the transaction.
    ///   2. Compute `new_budget = max(0.0, current - amount)` from the
    ///      smallest decoded budget.
    ///   3. Write the new value with an UPDATE inside the same transaction.
    ///   4. Commit.
    ///
    /// Returns the budget BEFORE the debit so the caller can determine whether
    /// the read that triggered the debit was the last permitted one.
    ///
    /// Refuses before debiting: a copy that does not decode returns the store's read refusal and nothing is
    /// written. A pre-1.17 wire form in `scope_json` or `lifetime_json` is
    /// refused as the other reads refuse it (`decode_stored`):
    /// `UnconvertedWireForm` with the re-issue fix-it on an estate stamped
    /// 1.17 or later, `LegacyWireForm` with the `mootx01 upgrade` fix-it
    /// below. The format stamp is read after the transaction closes, because
    /// `InMemoryStorage` holds its lock for the whole closure and a stamp read
    /// through `self.storage` inside it would wait on that lock.
    ///
    /// Returns `0.0` if the grant is absent. Grants use soft revocation, so this
    /// does not happen on the normal path, but the call must not fault on an
    /// absent row.
    ///
    /// Atomicity: the storage transaction is the concurrency boundary. For
    /// `InMemoryStorage`, `Storage::transaction` snapshots state and holds the
    /// storage lock for the entire closure, preventing any interleaved read or
    /// write from another thread. For `SqliteStorage`, WAL-mode SQLite's write
    /// serialisation provides the same guarantee. No concurrent caller can
    /// observe the pre-debit budget while the debit is in flight.
    pub fn debit_budget(&self, id: Uuid, amount: f64) -> Result<f64, GrantStoreError> {
        use persistence_kit::storage::IsolationLevel;
        let mut pre_budget = 0.0_f64;
        // The first copy that does not decode, with its decode error. Set
        // inside the transaction, which then writes nothing; resolved against
        // the format stamp once the transaction has closed.
        let mut refused: Option<(StorageRow, GrantStoreError)> = None;

        // Run the read-then-write atomically inside a transaction.
        // The closure captures `pre_budget` and `refused` by mutable
        // reference so the caller can observe them after commit.
        self.storage.transaction(
            IsolationLevel::Serializable,
            &mut |txn| {
                let pred = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id);
                let rows = txn.row_store().query(
                    "grants",
                    Some(&pred),
                    &[],
                    None,
                    None,
                )?;
                // Decode every copy before writing, so a copy the store
                // refuses to read is refused here too and no copy is debited.
                let mut copies = Vec::with_capacity(rows.len());
                for row in &rows {
                    match Self::decode_storage_row(row) {
                        Ok(copy) => copies.push(copy),
                        Err(error) => {
                            refused = Some((row.clone(), error));
                            return Ok(());
                        }
                    }
                }
                // The smallest budget among the copies (both spellings of the
                // id can match), so the debit written to every copy never
                // raises one. The budget is the decoded grant's, not the raw
                // column, so every copy counts, read as `decode_storage_row`
                // reads it.
                let current = copies
                    .iter()
                    .map(|copy| copy.grant.inference_remaining_budget)
                    .min_by(f64::total_cmp)
                    .unwrap_or(0.0);

                pre_budget = current;
                let new_budget = (current - amount).max(0.0);

                let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
                values.insert("inference_budget".to_string(), TypedValue::Float(new_budget));
                txn.row_store().update("grants", values, &pred)?;

                Ok(())
            },
        ).map_err(GrantStoreError::from)?;

        if let Some((row, error)) = refused {
            return Err(self.resolve_legacy_refusal(&row, error));
        }
        Ok(pre_budget)
    }
}
