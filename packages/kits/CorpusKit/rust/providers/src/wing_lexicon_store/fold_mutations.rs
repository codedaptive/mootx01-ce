//! `WingLexiconStore::fold_mutations`, and the chunked reference predicate it reads and deletes by.

use corpus_kit::corpus_provider_counts_store::PersistedCountsReference;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::checkpoint::{decode_checkpoint, Checkpoint};
#[cfg(feature = "test-seams")]
use super::pair_rollback::record_fold_pair_entries;
use super::pair_rollback::PairRollback;
use super::stored_reference::StoredReference;
use super::support::{storage_error, timestamp_millis, VERSION};
use super::{WingLexiconChange, WingLexiconError, WingLexiconStore};

/// Ids per `IN` list when `fold_mutations` reads or deletes a batch's
/// references: a whole import's ids in one list would pass SQLite's bound
/// parameter limit (999 on older builds), so the list is cut in chunks.
const REFERENCE_CHUNK: usize = 500;

fn reference_predicate(model: &str, ids: &[String]) -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("corpus_provider_count_references", "model_id"), TypedValue::Text(model.into())),
        StoragePredicate::Eq(Column::new("corpus_provider_count_references", "model_version"), TypedValue::Text(VERSION.into())),
        StoragePredicate::In(Column::new("corpus_provider_count_references", "content_id"),
            ids.iter().map(|id| TypedValue::Text(id.clone())).collect()),
    ])
}

impl WingLexiconStore {
    /// Fold one canonical source transaction's changes to this wing, in
    /// arrival order, into the writer's own transaction rows (no nested
    /// transaction). The counts row is read and decoded once and the batch's
    /// references are read in bounded `IN` chunks; each change then applies the
    /// single-change rules against that in-memory state, so a source written
    /// twice sees its own earlier change. One encode and one save close the
    /// batch. A single change is a batch of one.
    ///
    /// Per change, in order: a change whose current document already matches
    /// its reference is skipped (it writes nothing); the old pairs are
    /// subtracted only when the stored reference matches `previous`; the new
    /// pairs are added when the change can fold. Every pair write goes through
    /// the change's rollback record (the first-seen value of each entry it
    /// wrote), so a failed or work-limited change replays that record to
    /// restore its starting pairs, and restores its count, and records
    /// `revisedSource` / `workLimit`, which every later change sees and so does
    /// not fold. The checkpoint leaves dirty with `pending:<source id>` of the
    /// last change that was not skipped.
    pub fn fold_mutations(&self, wing_id: &str, changes: &[WingLexiconChange], now_secs: i64,
        rows: &Arc<dyn persistence_kit::RowStore>) -> Result<(), WingLexiconError> {
        let model = Self::model_id(wing_id)?;
        let now_millis = timestamp_millis(now_secs)?;
        if changes.is_empty() { return Ok(()); }
        let key = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new("corpus_provider_counts", "model_id"), TypedValue::Text(model.clone())),
            StoragePredicate::Eq(Column::new("corpus_provider_counts", "model_version"), TypedValue::Text(VERSION.into()))]);
        let stored = rows.query("corpus_provider_counts", Some(&key), &[], Some(1), None).map_err(storage_error)?;
        let mut state = Checkpoint::default();
        let mut count = 0usize;
        if let Some(row) = stored.first() {
            if let Some(TypedValue::Blob(bytes)) = row.get("counts") { state = decode_checkpoint(bytes).map_err(storage_error)?; }
            if let Some(TypedValue::Int(n)) = row.get("doc_count") { count = (*n).max(0) as usize; }
        }
        // Every id a change can read or write: its source id and its current
        // document's id. A key present with `None` has no reference row.
        let ids: BTreeSet<String> = changes.iter()
            .flat_map(|c| std::iter::once(c.source_id.clone()).chain(c.current.as_ref().map(|d| d.id.clone())))
            .collect();
        let mut refs: BTreeMap<String, Option<StoredReference>> = ids.iter().map(|id| (id.clone(), None)).collect();
        let ids: Vec<String> = ids.into_iter().collect();
        for chunk in ids.chunks(REFERENCE_CHUNK) {
            for row in rows.query("corpus_provider_count_references", Some(&reference_predicate(&model, chunk)), &[], None, None)
                .map_err(storage_error)? {
                let Some(TypedValue::Text(id)) = row.get("content_id") else { continue; };
                let stored = StoredReference {
                    revision: match row.get("revision") { Some(TypedValue::Int(n)) => Some(*n), _ => None },
                    digest: match row.get("digest") { Some(TypedValue::Text(s)) => Some(s.clone()), _ => None },
                };
                refs.insert(id.clone(), Some(stored));
            }
        }
        let mut touched = BTreeSet::new();
        let mut applied = false;
        for change in changes {
            let source_id = change.source_id.as_str();
            let reference = refs.get(source_id).cloned().flatten();
            let next = change.current.as_ref().filter(|d| Self::admitted(d));
            if reference.as_ref().zip(next).is_some_and(|(r, d)| r.matches(d)) { continue; }
            applied = true;
            let mut rollback = PairRollback::default();
            let original_count = count;
            let mut work_limited = state.reason.as_deref() == Some("workLimit");
            let mut can_fold = !matches!(state.reason.as_deref(), Some("revisedSource" | "workLimit"));
            let attempt = (|| -> Result<(), WingLexiconError> {
                if can_fold { if let Some(stored) = reference.as_ref() {
                    if let Some(old) = change.previous.as_ref().filter(|d| stored.matches(d)) {
                        let mut pairs = BTreeMap::new(); Self::add_pairs(&[old.clone()], &mut pairs)?;
                        if !rollback.subtract(&mut state.pairs, &pairs) { can_fold = false; }
                    } else { can_fold = false; }
                    count = count.saturating_sub(1);
                } }
                if let Some(next) = next.filter(|_| can_fold) {
                    let mut delta = BTreeMap::new(); Self::add_pairs(&[next.clone()], &mut delta)?;
                    rollback.add(&mut state.pairs, &delta)?; count += 1;
                }
                Ok(())
            })();
            match attempt {
                Ok(()) => {},
                Err(WingLexiconError::WorkLimit) => { can_fold = false; work_limited = true; },
                Err(error) => return Err(error),
            }
            #[cfg(feature = "test-seams")]
            record_fold_pair_entries(rollback.entries.len());
            // Optional derived work cannot roll back the canonical source write.
            // A failed delta is discarded in full by replaying the change's
            // rollback record, and its source reference removed; only a complete
            // rebuild can make these retained counts current again.
            if !can_fold { rollback.restore(&mut state.pairs); count = original_count; }
            state.dirty = true;
            state.reason = Some(if work_limited { "workLimit" } else if can_fold { "sourceMutation" } else { "revisedSource" }.into());
            state.membership_revision = format!("pending:{source_id}");
            refs.insert(source_id.to_string(), None);
            touched.insert(source_id.to_string());
            if let Some(next) = next.filter(|_| can_fold) {
                refs.insert(next.id.clone(), Some(StoredReference { revision: Some(next.revision), digest: Some(next.digest.clone()) }));
                touched.insert(next.id.clone());
            }
        }
        if !applied { return Ok(()); }
        // Write once: drop every touched reference, then write back the ones the
        // batch left folded (each carries this batch's `now`, as a per-change
        // upsert would).
        let touched: Vec<String> = touched.into_iter().collect();
        for chunk in touched.chunks(REFERENCE_CHUNK) {
            rows.delete("corpus_provider_count_references", &reference_predicate(&model, chunk)).map_err(storage_error)?;
        }
        for id in &touched {
            let Some(Some(StoredReference { revision: Some(revision), digest: Some(digest) })) = refs.get(id) else { continue; };
            self.counts.upsert_reference_into(&PersistedCountsReference {
                model_id: model.clone(), model_version: VERSION.into(), content_id: id.clone(),
                revision: *revision, digest: digest.clone(), updated_at_millis: now_millis,
                flags: 0, growth_term_digests: vec![],
            }, rows).map_err(storage_error)?;
        }
        self.save(&state, &model, count, now_millis, rows)
    }
}
