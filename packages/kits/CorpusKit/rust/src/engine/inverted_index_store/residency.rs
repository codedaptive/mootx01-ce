use super::{AsideBuildOutcome, AsideLog, InvertedIndexStore};
use crate::{BM25ResidentIndex, KeywordIndexResidency, KeywordPostingsChange, NonResidentReason};
use crate::engine::KeywordCorpusCounts;
use persistence_kit::ResidencyHint;
use std::collections::HashSet;
use std::sync::atomic::Ordering;

impl InvertedIndexStore {
    const LEDGER_KEY: &'static str = "bm25";
    pub(super) const ASIDE_KEY: &'static str = "bm25-aside";

    pub fn residency(&self) -> KeywordIndexResidency {
        if self.storage.configuration().residency_hint == ResidencyHint::DiskBacked {
            KeywordIndexResidency::NonResident(NonResidentReason::DiskBacked)
        } else if self.refused.load(Ordering::Acquire) {
            KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal)
        } else if self.drop_pending.load(Ordering::Acquire) {
            KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild)
        } else {
            KeywordIndexResidency::Resident
        }
    }

    pub(super) fn reserve(&self, bytes: u64) -> bool {
        self.ledger.reserve(&self.ledger_owner, Self::LEDGER_KEY, bytes)
    }

    pub(super) fn release_resident(&self) {
        self.ledger.release(&self.ledger_owner, Self::LEDGER_KEY);
    }

    pub(super) fn mark_resident(&self) {
        self.cold_build_done.store(true, Ordering::Release);
        self.drop_pending.store(false, Ordering::Release);
        self.refused.store(false, Ordering::Release);
    }

    pub(super) fn reserve_aside(&self, counts: KeywordCorpusCounts, wait: bool) -> Result<u64, AsideBuildOutcome> {
        let resident = self.lock_resident();
        let mut slot = self.lock_aside_log();
        if slot.is_some() || (!wait && !self.builds_on_query()) {
            return Err(AsideBuildOutcome::Busy);
        }
        if self.storage.configuration().residency_hint == ResidencyHint::DiskBacked {
            return Err(AsideBuildOutcome::Refused);
        }
        let bytes = BM25ResidentIndex::footprint(
            counts.postings.max(0).unsigned_abs(), counts.distinct_terms.max(0).unsigned_abs(),
            counts.documents.max(0).unsigned_abs(),
        );
        if !self.ledger.reserve(&self.ledger_owner, Self::ASIDE_KEY, bytes) {
            if resident.is_none() { self.refused.store(true, Ordering::Release); }
            return Err(AsideBuildOutcome::Refused);
        }
        let token = self.next_token.fetch_add(1, Ordering::Relaxed);
        *slot = Some(AsideLog { token, bytes, changes: None });
        Ok(token)
    }

    pub(super) fn append_to_aside(&self, changes: &[KeywordPostingsChange], has_resident: bool) {
        if changes.is_empty() { return; }
        let mut slot = self.lock_aside_log();
        let Some(log) = slot.as_mut() else { return };
        let Some(entries) = log.changes.as_mut() else { return };
        let terms: HashSet<_> = changes.iter().flat_map(|change| change.term_frequencies.keys()).collect();
        let postings = changes.iter().map(|change| change.term_frequencies.len()).sum::<usize>();
        let growth = BM25ResidentIndex::footprint(
            u64::try_from(postings).unwrap_or(u64::MAX), u64::try_from(terms.len()).unwrap_or(u64::MAX),
            u64::try_from(changes.len()).unwrap_or(u64::MAX),
        );
        log.bytes = log.bytes.saturating_add(growth).min(i64::MAX.unsigned_abs());
        if self.ledger.reserve(&self.ledger_owner, Self::ASIDE_KEY, log.bytes) {
            entries.extend_from_slice(changes);
        } else {
            if !has_resident { self.refused.store(true, Ordering::Release); }
            self.refused_token.store(log.token, Ordering::Release);
            self.discard_aside(&mut slot);
        }
    }
}
