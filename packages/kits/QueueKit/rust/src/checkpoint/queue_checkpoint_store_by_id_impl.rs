// impl QueueCheckpointStore: the keyed reads (payloads_by_id, has_checkpoint), a second inherent impl block (S-535).

use crate::persistencekit::QUEUE_KIT_TABLE_NAME as TABLE;
use crate::{JobId, QueueError, StreamId};
use persistence_kit::{StoragePredicate as P, TypedValue as V};

use super::{
    checkpoint_key, col, error, is_checkpoint, prefix_range, QueueCheckpointStore, IDS_PER_QUERY,
    PROBE_COLUMNS,
};

impl QueueCheckpointStore {
    /// Read the retained payloads of the named checkpoints only, by key, in
    /// batched `IN` queries. The cost scales with `ids.len()`, not with the
    /// number of checkpoints in the stream, which is what `payloads` costs.
    /// Matches the stream-qualified key and the bare id the way `read`
    /// does.
    ///
    /// Returns `(id, payload)` for each requested id that has a row, in
    /// request order. Absent ids are omitted; duplicate request ids are
    /// answered once. When a stream-qualified row and a bare-id row both
    /// exist for one id, the stream-qualified row wins.
    pub fn payloads_by_id(
        &self,
        stream: &StreamId,
        ids: &[JobId],
    ) -> Result<Vec<(JobId, Vec<u8>)>, QueueError> {
        let mut wanted: Vec<&JobId> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for id in ids {
            if seen.insert(id.0.as_str()) {
                wanted.push(id);
            }
        }
        // logical id -> (row was stream-qualified, payload)
        let mut found: std::collections::HashMap<&str, (bool, Vec<u8>)> = Default::default();
        for chunk in wanted.chunks(IDS_PER_QUERY) {
            let mut by_row_id: std::collections::HashMap<String, (&str, bool)> = Default::default();
            for id in chunk {
                by_row_id.entry(checkpoint_key(id, stream)).or_insert((id.0.as_str(), true));
                by_row_id.entry(id.0.clone()).or_insert((id.0.as_str(), false));
            }
            // Keyed by id alone: with `stream_id` and `status` in the WHERE, SQLite answers the
            // IN lists by walking the stream's whole (stream_id, status) index range instead of
            // probing the primary key, a cost that grows with the stream. The fence is applied to
            // the returned rows instead (`is_checkpoint`).
            let rows = self
                .storage
                .row_store()
                .query(
                    TABLE,
                    Some(&P::Or(vec![
                        P::In(col("id"), chunk.iter().map(|id| V::Text(checkpoint_key(id, stream))).collect()),
                        P::In(col("id"), chunk.iter().map(|id| V::Text(id.0.clone())).collect()),
                    ])),
                    &[],
                    None,
                    None,
                )
                .map_err(error)?;
            for row in rows.into_iter().filter(|row| is_checkpoint(row, stream)) {
                let Some(V::Text(row_id)) = row.get("id") else { continue };
                let Some(&(id, qualified)) = by_row_id.get(row_id) else { continue };
                let Some(V::Blob(payload)) = row.get("payload") else {
                    return Err(QueueError::BackendUnavailable("invalid checkpoint payload".into()));
                };
                if found.get(id).is_some_and(|(q, _)| *q || !qualified) {
                    continue;
                }
                found.insert(id, (qualified, payload.clone()));
            }
        }
        Ok(wanted
            .into_iter()
            .filter_map(|id| found.remove(id.0.as_str()).map(|(_, payload)| (id.clone(), payload)))
            .collect())
    }

    /// Whether the stream holds at least one retained checkpoint whose logical
    /// id starts with `id_prefix`. Matches both the stream-qualified key and the
    /// bare id. Each key form is one primary-key range probe with limit 1 that
    /// projects [`PROBE_COLUMNS`], so no payload is read; the bare-id probe runs
    /// only when the stream-qualified one finds nothing.
    pub fn has_checkpoint(&self, stream: &StreamId, id_prefix: &str) -> Result<bool, QueueError> {
        // Both key forms share their id range with rows that are not this stream's
        // checkpoints: bare ids belong to any stream and sit among ordinary jobs, and nothing
        // reserves the `checkpoint:` namespace on enqueue, so an ordinary job or another
        // stream's row can carry an id inside the stream-qualified range too. The first row in
        // either range may therefore not be this stream's checkpoint, so the fence has to be
        // in the WHERE for limit 1 to answer. It is written `NOT (column != value)` rather than
        // `column = value` so SQLite cannot answer it from `idx_queuekit_stream`: given the
        // plain equalities, it walks the stream's whole `(stream_id, status)` range to test
        // each entry's id (measured 12 ms on a 200,000-row stream, against under 0.1 ms on the
        // primary-key range). The negated form selects exactly the rows the equality does: a
        // NULL makes both unknown.
        let rows = self.storage.row_store();
        let probe = |prefix: &str| -> Result<bool, QueueError> {
            let fenced = P::And(vec![
                prefix_range(prefix),
                P::Not(Box::new(P::Neq(col("stream_id"), V::Text(stream.0.clone())))),
                P::Not(Box::new(P::Neq(col("status"), V::Text("checkpoint".into())))),
            ]);
            let found = rows.query_projected(TABLE, PROBE_COLUMNS, Some(&fenced), &[], Some(1), None).map_err(error)?;
            Ok(found.iter().any(|row| is_checkpoint(row, stream)))
        };
        if probe(&checkpoint_key(&JobId(id_prefix.to_string()), stream))? { return Ok(true); }
        probe(id_prefix)
    }
}
