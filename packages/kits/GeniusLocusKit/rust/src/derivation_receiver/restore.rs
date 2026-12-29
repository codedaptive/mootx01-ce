//! `EstateCoordinator` survivor restore for acceptance pointers whose result is gone.

use crate::{EstateCoordinator, EstateHandle};
use crate::derivations::DerivationStore;
use persistence_kit::Storage;
use queuekit::{HLC, JobId, StreamId};
use std::sync::Arc;
use super::DerivationReceiverPolicies;

/// Survivors re-ranked per work key: the results of one work key are a
/// handful of attempts, so 64 bounds a pathological history without cutting a
/// real one.
pub(super) const SURVIVOR_LIMIT: usize = 64;

impl EstateCoordinator {
    /// One bounded page of the acceptance-pointer scan, behind its own cursor
    /// (stream `p14-derivation-dangling`): a pointer whose result row is gone
    /// (a discard or retraction that arrived by sync) gets its best surviving
    /// result back (`restore_best_survivor`). The cursor wraps to the first
    /// pointer after the last page. Returns how many work keys accept again.
    pub(super) fn restore_dangling_acceptances(&self, handle: &EstateHandle, storage: &Arc<dyn Storage>,
        checkpoints: &queuekit::QueueCheckpointStore, limit: usize, now_millis: i64,
        policies: &DerivationReceiverPolicies) -> Result<usize,String> {
        let stream = StreamId("p14-derivation-dangling".into()); let job = JobId("cursor".into());
        let prior = checkpoints.read(&job,&stream).map_err(|e|e.to_string())?;
        let after = prior.as_deref().and_then(|b|std::str::from_utf8(b).ok()).filter(|s|!s.is_empty());
        let (dangling,last) = DerivationStore::new(Arc::clone(storage)).dangling_acceptances(after,limit).map_err(|e|e.to_string())?;
        let mut restored = 0;
        for work_key_digest in &dangling {
            if self.restore_best_survivor(handle,storage,work_key_digest,None,policies,now_millis)? { restored += 1; }
        }
        checkpoints.compare_and_swap(&job,&stream,prior.as_deref(),last.as_deref().unwrap_or("").as_bytes(),
            HLC {physical_time:now_millis,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;
        Ok(restored)
    }

    /// Re-ranks the surviving results of a work key whose accepted result is
    /// gone. The candidates are `DerivationStore::restore_candidates`: the
    /// results this device's acceptance ranked, best stored rank first, then
    /// the publications it never ranked. Each one goes through the whole receiver
    /// acceptance again (source, policy, parts, artifact and fact rows), so a
    /// stored rank only orders the candidates and never admits one, and
    /// `commit`'s order (rank, then completion, then this device's active
    /// fact-extractor recipe, then partial coverage, then the lower result ID;
    /// a same-content replay of the active recipe is retained) picks the best
    /// of those that still validate. A
    /// candidate whose acceptance fails with an error is passed over like one
    /// that does not validate, so one broken survivor never blocks the others,
    /// the arriving result or the pointer scan. Returns whether the work key
    /// accepts a result again.
    pub(super) fn restore_best_survivor(&self, handle: &EstateHandle, storage: &Arc<dyn Storage>, work_key_digest: &str,
        excluding: Option<&str>, policies: &DerivationReceiverPolicies, now_millis: i64) -> Result<bool,String> {
        let derivations = DerivationStore::new(Arc::clone(storage));
        for candidate in derivations.restore_candidates(work_key_digest,SURVIVOR_LIMIT).map_err(|e|e.to_string())? {
            if Some(candidate.as_str()) == excluding { continue; }
            let _ = self.accept_received(handle,&candidate,policies,now_millis,false);
        }
        Ok(!derivations.acceptance_is_dangling(work_key_digest).map_err(|e|e.to_string())?)
    }
}
