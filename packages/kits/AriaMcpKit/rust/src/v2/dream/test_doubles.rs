//! Stand-in authorities and lowers for the dream service tests.
use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::{
    V2DreamAdmission, V2DreamAuthority, V2DreamAuthorityError, V2DreamCycleReceipt, V2DreamLower,
    V2DreamRequest, V2DreamSourceOutcome,
};

#[derive(Clone)]
pub(super) struct Authority { pub(super) admission: V2DreamAdmission }
impl V2DreamAuthority for Authority {
    fn admit(
        &self,
        requested: Option<Uuid>,
        _requested_now: Option<i64>,
    ) -> Result<V2DreamAdmission, V2DreamAuthorityError> {
        if requested.is_none() || requested == Some(self.admission.estate_id) {
            Ok(self.admission.clone())
        } else {
            Err(V2DreamAuthorityError::Unavailable)
        }
    }
    fn revalidate(&self, _: &V2DreamAdmission) -> Result<(), ()> { Ok(()) }
}

pub(super) struct Lower(pub(super) V2DreamSourceOutcome);
impl V2DreamLower for Lower {
    fn run(&self, _: &V2DreamAdmission, _: &V2DreamRequest) -> Result<V2DreamSourceOutcome, ()> { Ok(self.0.clone()) }
}

/// Records how many times the lower ran, so a test can prove the service
/// never reached it. The dreaming cycle prunes recall traces at the
/// admitted instant minus thirty days, so "the lower did not run" is the
/// assertion that proves an out-of-range clock cannot destroy anything.
pub(super) struct CountingLower {
    pub(super) calls: Arc<Mutex<usize>>,
    pub(super) seen_now: Arc<Mutex<Option<i64>>>,
}
impl V2DreamLower for CountingLower {
    fn run(
        &self,
        admission: &V2DreamAdmission,
        _: &V2DreamRequest,
    ) -> Result<V2DreamSourceOutcome, ()> {
        *self.calls.lock().unwrap() += 1;
        *self.seen_now.lock().unwrap() = Some(admission.now_millis);
        Ok(V2DreamSourceOutcome::Completed(V2DreamCycleReceipt {
            candidates_considered: 0,
            proposals_emitted: Vec::new(),
            dreamed_tunnel_pairs: Vec::new(),
            suppressed_duplicates: 0,
            below_threshold: 0,
            contradictions_proposed: 0,
            contradiction_candidates_borderline: 0,
            subjects_backfilled: None,
            associations_written: None,
            associations_non_unique_probes: None,
        }))
    }
}

/// Refuses every admission with an out-of-range argument, standing in for
/// `SelectedDreamAuthority` rejecting a `now` beyond the 24-hour ceiling.
pub(super) struct RefusingAuthority;
impl V2DreamAuthority for RefusingAuthority {
    fn admit(
        &self,
        _: Option<Uuid>,
        _: Option<i64>,
    ) -> Result<V2DreamAdmission, V2DreamAuthorityError> {
        Err(V2DreamAuthorityError::InvalidArgument(
            "Argument 'now' must not be more than 24 hours in the future.".to_owned(),
        ))
    }
    fn revalidate(&self, _: &V2DreamAdmission) -> Result<(), ()> { Ok(()) }
}

/// Admits the caller's instant when one is supplied and its own otherwise,
/// mirroring the resolve step in `SelectedDreamAuthority::admit`.
pub(super) struct AdmittingAuthority { pub(super) admission: V2DreamAdmission }
impl V2DreamAuthority for AdmittingAuthority {
    fn admit(
        &self,
        _: Option<Uuid>,
        requested_now: Option<i64>,
    ) -> Result<V2DreamAdmission, V2DreamAuthorityError> {
        let mut admitted = self.admission.clone();
        if let Some(proposed) = requested_now { admitted.now_millis = proposed; }
        Ok(admitted)
    }
    fn revalidate(&self, _: &V2DreamAdmission) -> Result<(), ()> { Ok(()) }
}
