// brain/duty_census/estate_coordinator_debt.rs — the coordinator's duty debt:
// the audit fold, the cached or fresh count, and its reading.

use std::collections::HashSet;

use substrate_types::hlc::HLC;

use super::{duties_touched_by, DutyCensusReading, AUDIT_FOLD, CAPTURE_VERB, MAX_FOLDS};
#[cfg(any(test, feature = "test-seams"))]
use super::DutyCensus;
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The census state of `handle`, for tests that pin the fold.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn duty_census(&self, handle: &EstateHandle) -> Option<DutyCensus> {
        self.duty_census.borrow().get(handle).cloned()
    }

    /// Fold the audit events written since the last census into the dirty
    /// set and advance the cursor. A handle not in the registry gets
    /// `EstateNotOpen` before any census entry is made.
    pub(crate) fn fold_duty_census(&self, handle: &EstateHandle, now_millis: i64) -> Result<(), GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let mut map = self.duty_census.borrow_mut();
        let census = map.entry(*handle).or_default();
        let Some(start) = census.cursor else {
            // First census of this open: everything is dirty already; the
            // cursor is the last instant of the previous millisecond.
            census.cursor = Some(HLC { physical_time: now_millis - 1, logical_count: i32::MAX, node_id: i32::MAX });
            return Ok(());
        };
        let all: HashSet<DutyKind> = DutyKind::ALL.iter().copied().collect();
        let mut after = start;
        let mut folds = 0usize;
        let mut centroid_source_changed = false;
        while folds < MAX_FOLDS {
            let events = estate.audit_events(Some(after), AUDIT_FOLD).map_err(|e| {
                GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("duty census: audit fold: {e}") }
            })?;
            let Some(last) = events.last() else { break };
            for event in &events {
                let touched = duties_touched_by(&event.verb);
                // A capture adds a drawer with no vectors yet: its sources reach the container
                // centroids through a keyed fold when it is encoded, so it owes no rebuild. Every
                // other structural write may change a source the lanes already hold.
                if touched.contains(&DutyKind::SpanEncode) && event.verb != CAPTURE_VERB { centroid_source_changed = true; }
                if census.dirty.len() != all.len() { census.dirty.extend(touched); }
            }
            after = last.hlc;
            folds += 1;
            if events.len() < AUDIT_FOLD { break; }
        }
        if folds == MAX_FOLDS {
            // More may remain: count everything again next time rather than
            // trust a partial fold.
            census.dirty = all;
        }
        if centroid_source_changed && self.vector_stores.contains_key(handle) {
            self.mark_container_centroids_dirty(handle, now_millis).map_err(|e|
                GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("centroid dirty marker: {e}"),
                })?;
        }
        census.cursor = Some(after);
        Ok(())
    }

    pub fn duty_debt_at(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<usize, GeniusLocusKitError> {
        self.estate_for(handle)?;
        if !self.duty_prerequisite_met(handle, kind) {
            self.record_duty_reading(handle, kind, 0, now_millis);
            return Ok(0);
        }
        if kind == DutyKind::FactsBackfill {
            return Ok(self.facts_backfill_debt(handle));
        }
        if self.foreground_gate.is_busy() {
            return Ok(self.duty_census_held(handle, kind));
        }
        if kind == DutyKind::SpanEncode && self.span_encode_lane_off_reason(handle).is_some() {
            return self.lane_off_span_encode_debt(handle, now_millis);
        }
        self.fold_duty_census(handle, now_millis)?;
        let clean = self.duty_census.borrow().get(handle)
            .filter(|census| kind != DutyKind::RootRebuild && !census.dirty.contains(&kind))
            .and_then(|census| census.counts.get(&kind).copied());
        if let Some(count) = clean {
            self.record_duty_reading(handle, kind, count, now_millis);
            return Ok(count);
        }
        let Some(count) = self.count_duty_debt(handle, kind, now_millis)? else {
            return Ok(self.duty_census_held(handle, kind));
        };
        {
            let mut map = self.duty_census.borrow_mut();
            let census = map.entry(*handle).or_default();
            census.counts.insert(kind, count);
            census.dirty.remove(&kind);
        }
        self.record_duty_reading(handle, kind, count, now_millis);
        Ok(count)
    }

    /// Keep `count` as the census's latest answer for `kind` on `handle`. A
    /// handle that is not open gets no census.
    pub(super) fn record_duty_reading(&self, handle: &EstateHandle, kind: DutyKind, count: usize, now_millis: i64) {
        if self.estate_for(handle).is_err() { return; }
        self.duty_census.borrow_mut().entry(*handle).or_default()
            .readings.insert(kind, DutyCensusReading { count, at_millis: now_millis });
    }

    /// Whether the duty's prerequisite is present; a duty without one owes
    /// nothing whatever the estate holds.
    pub(crate) fn duty_prerequisite_met(&self, handle: &EstateHandle, kind: DutyKind) -> bool {
        match kind {
            DutyKind::SpanEncode => {
                let provisioned = self.estate_for(handle).ok().is_some_and(|estate| matches!(
                    estate.meta(Self::EMBEDDING_PROVIDER_META_KEY),
                    Ok(Some(ref id)) if id == Self::ENCODER_PROVIDER_ID
                ));
                provisioned && self.vector_stores.contains_key(handle)
            }
            DutyKind::SubjectBackfill => self.subject_producers.contains_key(handle),
            DutyKind::FactExtraction => self.fact_extractors.contains_key(handle),
            DutyKind::WingLexicon | DutyKind::RoomTopics | DutyKind::RetrainBasis => self.corpus_for(handle).is_some(),
            DutyKind::LatticeScore => self.lattice_scorers.contains_key(handle),
            DutyKind::RootRebuild => self.room_rollup_watches.borrow().contains_key(handle),
            DutyKind::AnomalySweep | DutyKind::ChestRebin | DutyKind::FactsBackfill => true,
        }
    }
}
