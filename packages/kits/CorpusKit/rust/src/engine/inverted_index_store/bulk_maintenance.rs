use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::atomic::Ordering;

use persistence_kit::{IsolationLevel, ResidencyHint, StoragePredicate, StorageResult, TypedValue};

use super::InvertedIndexStore;
use crate::{BM25ResidentIndex, KeywordPostingsChange};

impl InvertedIndexStore {
    pub fn durable_commit_count(&self) -> u64 {
        self.durable_commits.load(Ordering::Relaxed)
    }

    pub fn merge_shard(
        &self, shard_path: &str, items: &[(String, HashMap<String, usize>, usize)],
    ) -> StorageResult<()> {
        if items.is_empty() { return Ok(()); }
        self.begin_writes();
        let rows = self.storage.row_store();
        let mut seen = BTreeSet::new();
        let mut added = HashSet::new();
        let mut removed = HashMap::<String, Vec<TypedValue>>::new();
        let changes = items.iter().filter(|(id, _, _)| seen.insert(id)).map(|(id, terms, length)| {
            let prior = self.prior_terms(rows.as_ref(), id)?;
            let old_length = Self::prior_length(rows.as_ref(), id)?;
            let mut change = KeywordPostingsChange::new(id.clone(), terms.clone(), *length, prior);
            change.counts_delta = Some(Self::counts_delta(rows.as_ref(), &change, old_length, &added, &removed)?);
            added.extend(terms.keys().cloned());
            for term in change.prior_terms.iter().flatten().filter(|term| !terms.contains_key(*term)) {
                removed.entry(term.clone()).or_default().push(TypedValue::Text(id.clone()));
            }
            Ok(change)
        }).collect::<StorageResult<Vec<_>>>().inspect_err(|_| self.abandon_writes())?;
        let admitted = seen.into_iter().map(|id| format!("'{}'", id.replace("'", "''"))).collect::<Vec<_>>().join(",");
        let copy_sql = [
            format!("DELETE FROM iix_termfreqs WHERE item_id IN ({admitted})"),
            format!("INSERT OR REPLACE INTO iix_termfreqs (term, item_id, freq) \
                     SELECT term, item_id, freq FROM shard.iix_termfreqs \
                     WHERE item_id IN ({admitted}) ORDER BY term, item_id"),
            format!("INSERT OR REPLACE INTO iix_doclens (item_id, length) \
                     SELECT item_id, length FROM shard.iix_doclens \
                     WHERE item_id IN ({admitted}) ORDER BY item_id"),
        ];
        self.storage.merge_shard(shard_path, &copy_sql).inspect_err(|_| self.abandon_writes())?;
        self.commit_writes(&changes);
        Ok(())
    }

    pub fn clear_all(&self) -> StorageResult<()> {
        self.begin_writes();
        let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            rows.delete("iix_termfreqs", &StoragePredicate::IsTrue)?;
            rows.delete("iix_doclens", &StoragePredicate::IsTrue)?;
            Ok(())
        });
        if outcome.is_ok() {
            let mut resident = self.lock_resident();
            {
                let mut slot = self.lock_aside_log();
                if slot.as_ref().is_some_and(|log| log.changes.is_some()) {
                    self.discard_aside(&mut slot);
                }
            }
            let alone = self.sessions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).open == 1;
            let schedule = if alone {
                *self.lock_counts() = Some(crate::engine::KeywordCorpusCounts::ZERO);
                self.install_empty_resident(&mut resident)
            } else {
                *self.lock_counts() = None;
                self.drop_resident(&mut resident, false)
            };
            self.finish_writes();
            drop(resident);
            if schedule { self.schedule_rebuild(); }
            self.durable_commits.fetch_add(1, Ordering::Relaxed);
        } else {
            self.abandon_writes();
        }
        outcome
    }

    /// Leaves the empty resident index a sole session's clear-all owes, and returns whether the
    /// rebuild duty must be scheduled once the resident lock drops.
    fn install_empty_resident(&self, resident: &mut Option<BM25ResidentIndex>) -> bool {
        if resident.is_some() {
            self.release_resident();
        } else {
            if !self.cold_build_done.load(Ordering::Acquire)
                || self.storage.configuration().residency_hint == ResidencyHint::DiskBacked {
                return false;
            }
            // No resident index means no "bm25" reservation is held (a refused cold build or a
            // drop released it), so installing without asking would hold resident memory the
            // ledger never granted. A refusal takes the drop bookkeeping: the store reports
            // the ledger refusal and the duty is scheduled to rebuild when the ledger grants;
            // a store with no scheduler builds on its next query instead.
            if !self.reserve(BM25ResidentIndex::footprint(0, 0, 0)) {
                return self.drop_resident(resident, true);
            }
        }
        *resident = Some(BM25ResidentIndex::new(&HashMap::new(), &HashMap::new()));
        self.mark_resident();
        false
    }

    pub fn document_count(&self) -> StorageResult<usize> {
        self.storage.row_store().count("iix_doclens", None)
    }
}
