// settle_record_filter.rs: which trainable slots a young-basis settle's pass
// leaves alone for one record. The settle retrains only its selected models.
// For a record whose checkpoint is current with its source, an unselected
// trained trainable slot is skipped only when the record's coverage row for
// that slot carries the slot's current basis digest: the row proves the
// record's vector under the serving basis is there. A record with no such row
// (indexed stateless-only, or before the slot first trained) or with one under
// another basis (a first-ingest retrain of the slot) is written for the slot
// with its serving basis into its serving generation, as a record behind its
// source is. The checkpoint bitmap's generation cannot decide this: it is one
// engine-wide counter that the settle's own training bumps. An unselected slot
// does not train during the pass, so its digest, read once per pass, holds for
// the whole pass. A model whose building shadow the settle abandoned before the
// pass gets no covered set: a record ingested while that shadow was building
// has a coverage row at the current digest but its vector went into the
// abandoned shadow, so every record is written for that model into its serving
// generation, with a new coverage row.
//
// Tests: rust/tests/integration/settle_young_slots_only_tests.rs and
// settle_uncovered_slot_tests.rs.

use super::*;

/// A settle pass's scope: the models it retrains (`only`), and for each
/// unselected trained trainable slot whose shadow the settle did not abandon
/// the content IDs its coverage rows hold at its current basis digest.
pub(super) struct SettleScope<'a> {
    pub(super) only: &'a [String],
    covered: Vec<(String, HashSet<CorpusContentId>)>,
}

impl CorpusContentEngine {
    /// The scope of a settle's pass over `only`, after it abandoned the
    /// building shadows of `abandoned`. Read once per pass: each covered set
    /// scans the model's coverage rows; an abandoned model's are not read.
    pub(super) fn settle_scope<'a>(&self, only: &'a [String], abandoned: &[String]) -> CorpusKitResult<SettleScope<'a>> {
        let mut covered = Vec::new();
        for slot in &self.slots {
            if slot.fresh_basis_blob.is_none()
                || only.contains(&slot.model_id)
                || abandoned.contains(&slot.model_id)
            {
                continue;
            }
            let digest = slot
                .basis_digest
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("basis digest mutex poisoned".into()))?
                .clone();
            // An untrained slot cannot embed; the write paths skip it.
            if digest.is_empty() {
                continue;
            }
            let ids = self.coverage_store.covered_content_ids(&slot.model_id, &digest)?;
            covered.push((slot.model_id.clone(), ids));
        }
        Ok(SettleScope { only, covered })
    }

    /// Whether `existing` covers `record` exactly (not removed, same revision,
    /// digest and index version). The removed check is belt-and-suspenders:
    /// soft_remove resets revision=0, so the revision check already fails.
    pub(super) fn checkpoint_is_current(existing: &CorpusIndexState, record: &CorpusContentRecord) -> bool {
        !existing.is_removed()
            && existing.revision == record.revision
            && existing.digest == record.digest
            && existing.index_version == CONTENT_ENGINE_INDEX_VERSION
    }
}

/// The unselected trainable models a settle's pass skips for the record `id`:
/// none outside a settle or for a record whose checkpoint is not `current`,
/// else each whose coverage row for `id` holds its current basis digest. The
/// caller writes no vector or coverage row for them and sets their coverage
/// bits in the new checkpoint, which the coverage row proves.
pub(super) fn settle_record_filter<'s>(settle: Option<&'s SettleScope<'_>>, current: bool, id: &str) -> Vec<&'s str> {
    match settle {
        Some(scope) if current => scope
            .covered
            .iter()
            .filter(|(_, ids)| ids.contains(id))
            .map(|(model_id, _)| model_id.as_str())
            .collect(),
        _ => Vec::new(),
    }
}
