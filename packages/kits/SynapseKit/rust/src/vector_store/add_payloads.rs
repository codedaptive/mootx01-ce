//! `VectorStore`: the typed-payload batch writes.

use super::*;

impl VectorStore {
    /// Bulk-upsert N typed payloads in one call — the import/migration path.
    ///
    /// The amortised counterpart to `add_payload` for import, migration, and
    /// any caller that has many vectors ready at once:
    ///
    ///   • Each row is upserted to the `vectors` table (durable source of
    ///     truth — O(N) table writes, unavoidable and not the disease).
    ///   • Binary lane: prior slots for replaced keys are tombstoned in ONE
    ///     pass, all new slots appended in ONE pass, the sidecar written ONCE
    ///     (via `append_batch`), and both indexes rebuilt ONCE from the final
    ///     array — not per row. So a batch of N binary vectors costs O(1)
    ///     sidecar writes and O(1) index builds.
    ///   • Float lane (SPEC B-3b, B-13h): each serving float32 row enters its
    ///     model's resident exact float index and HNSW graph as `add_payload`
    ///     does, under every residency hint: a replaced vector supersedes its
    ///     old entry and node, the graph's partition is marked dirty for
    ///     `flush()`, and the model's membership epoch is bumped so an
    ///     overtaken rebuild, load or exact build abandons its install. The
    ///     mirror applies the row the table holds after commit (mirror order).
    ///     A model with neither lane resident builds or loads on its next
    ///     float query.
    ///   • Change of kind (SPEC B-13h): the kind the batch leaves at a logical
    ///     position is its last input's kind. A position left holding a
    ///     non-binary row has its resident binary slots retired, and one left
    ///     holding a non-float row drops its model's float lane, so nothing of
    ///     a replaced kind keeps serving the key.
    ///
    /// The memory-only (no-sidecar) path builds the combined array once and
    /// calls `build` once, so it is bounded too — no per-row array clone.
    ///
    /// Search output is identical to inserting the same rows one-by-one (the
    /// (distance ASC, vec_hash ASC, key ASC) total order is applied at query time).
    pub fn add_payloads(&self, batch: &[VectorPayloadInput]) -> Result<(), SynapseKitError> {
        if batch.is_empty() { return Ok(()); }
        for input in batch {
            input.payload.require_finite(|| format!("add_payloads({}, {})", input.item_id, input.vector_index))?;
        }
        let _permit = self.admission.ordinary()?;
        self.write_payload_batch(batch, &self.storage.row_store(), false)
    }

    /// `add_payloads`, with the table rows written through `rows`: pass a
    /// transaction block's `txn.row_store()` when the batch is part of a
    /// caller's block, so the rows are in that transaction on every backend
    /// (PERSISTENCEKIT_SPEC B-2a). Unlike `add_payloads`, this call writes rows
    /// only: resident installation follows the outermost commit's notifications.
    /// A rollback emits none, so staging never changes a resident lane.
    ///
    /// This store's shadow-session rows instead use the session gate, route from
    /// the supplied registry and defer accounting and publication debt until commit.
    /// Errors: `NonFiniteVector` when any payload carries a NaN or infinite
    /// float (SPEC B-13g); nothing in the batch is written.
    pub fn add_payloads_into(
        &self,
        batch: &[VectorPayloadInput],
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), SynapseKitError> {
        if session_for_rows(rows).is_some_and(|session| session.owner.upgrade()
            .is_some_and(|owner| Arc::ptr_eq(&owner, &self.state))) {
            return self.write_session_payloads(batch, rows);
        }
        if batch.is_empty() { return Ok(()); }
        for input in batch {
            input.payload.require_finite(|| format!("add_payloads({}, {})", input.item_id, input.vector_index))?;
        }
        let _permit = self.admission.ordinary()?;
        // Registration is complete before any row is staged. Rollback emits no
        // notification, and no staged payload is ever mirrored into a resident lane.
        self.ensure_commit_observer()?;
        self.write_payload_batch(batch, rows, true)
    }
}
