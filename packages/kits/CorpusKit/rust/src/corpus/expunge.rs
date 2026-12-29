// expunge.rs: `Corpus::expunge`, hard-deletes a source.

use super::*;

impl Corpus {
    /// Erase `source_id`: record the erasure fact, scrub the chunks it covers, and remove the
    /// source from recall. `now_millis` is the caller's instant, Unix epoch milliseconds; the
    /// expunge reads no wall clock.
    ///
    /// One transaction validates composition initialization, raises the chunk clock over
    /// held source stamps, mints and inserts an immutable erasure fact, scrubs the covered
    /// text and hashes, and recomputes the source root. Exact covered keys are dropped and
    /// permanently fenced through Federation's public APIs for every durably initialized
    /// engine, including disabled engines. Intent or missing instance binding refuses
    /// operationally; a foreign-store failure rolls back fact, scrub, root, drops and fence.
    /// No table probe or engine-schema initialization is performed merely to erase.
    ///
    /// The send boundary is this transaction's commit relative to the engine's last
    /// pre-transport fence read. A read seeing the committed fence sends no erased key;
    /// a read before commit permits a pre-erasure send. The receiver applies coverage
    /// in either arrival order; no ordering across sync transports is promised.
    /// After commit, local source removal records `removed_at = now_millis`. Inbound
    /// cleanup instead removes exact covered chunk IDs and never removes a whole source.
    pub fn expunge(&self, source_id: &str, now_millis: i64) -> CorpusKitResult<()> {
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let rows = txn.row_store();
                let engines = crate::sync_engine_state_store::initialized_engines_in(rows.as_ref(), &self.storage, None)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("expunge initialized engines: {e:?}")))?;
                // Read both held erasure and chunk floors inside this transaction. A fact
                // still floors the mint when the source holds no chunks; the clock lock is a leaf lock.
                // These in-memory raises may survive transaction rollback; they only make later stamps higher.
                if let Some(held) = crate::erasure_store::stamp_in(rows.as_ref(), source_id)? {
                    self.estate_clocks.raise_chunks(held)?;
                }
                if let Some(held) = crate::bundle_store::held_source_stamp_in(rows.as_ref(), source_id)? {
                    self.estate_clocks.raise_chunks(held)?;
                }
                let minted = self.estate_clocks.chunk_stamp(now_millis)?;
                let stored = crate::erasure_store::merge_into(
                    rows.as_ref(),
                    source_id,
                    minted,
                    crate::erasure_store::Write::Local,
                )?;
                crate::bundle_store::scrub_source_in(rows.as_ref(), source_id, stored)?;
                let covered = crate::bundle_store::covered_source_chunk_ids_in(rows.as_ref(), source_id, stored)?;
                crate::sync_engine_state_store::retire_chunk_keys_in(txn, &engines, &covered)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("expunge retire chunk keys: {e:?}")))?;
                Ok(())
            },
            |e| CorpusKitError::StoreUnavailable(format!("expunge transaction: {e:?}")),
        )?;
        self.reconcile_erasure_derived_state()?;
        self.remove_at(source_id, now_millis)
    }
}
