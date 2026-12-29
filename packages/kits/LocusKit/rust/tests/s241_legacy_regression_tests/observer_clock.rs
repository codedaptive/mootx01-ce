// codechi:test rit
//! The batch hands every observer session the batch `now`.
//! `ClockObserver` and `ClockSession` are this test's own observer fake, so they stay here, not in support.rs.

use std::sync::{Arc, Mutex};
use locus_kit::drawer_store::{AtomicConflictProposalBatchOutcome, FiledConflictProposalOutcome};
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::error::StorageResult;
use persistence_kit::{RowStore, StorageRow};
use super::support::{NOW, BACKENDS, open, request_with, contradiction_tunnels};

/// Records the finish clock of every source transaction.
struct ClockObserver {
    finished_at: Arc<Mutex<Vec<i64>>>,
}

struct ClockSession {
    finished_at: Arc<Mutex<Vec<i64>>>,
}

impl SourceMutationObserver for ClockObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        Arc::new(ClockSession { finished_at: self.finished_at.clone() })
    }
}

impl SourceMutationSession for ClockSession {
    fn observe(&self, _before: Option<&StorageRow>, _after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        Ok(())
    }

    fn finish(&self, _rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()> {
        self.finished_at.lock().unwrap().push(now);
        Ok(())
    }
}

/// The batch hands every observer session the batch `now`: finish receives exactly that
/// instant, and a two-request batch stamps its created edge with it.
#[test]
fn legacy_observer_finish_gets_the_batch_clock() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        let finished_at = Arc::new(Mutex::new(Vec::new()));
        let installed = fixture.store.set_source_mutation_observer(Some(Arc::new(ClockObserver { finished_at: finished_at.clone() })));
        assert!(installed, "the store must accept a source-mutation observer");
        let batch = [request_with(&fixture, "aria-v2:evidence-1")];
        fixture.store.atomic_file_conflict_proposals(&batch, NOW + 7).unwrap();
        let clocks = finished_at.lock().unwrap().clone();
        if clocks != vec![NOW + 7] {
            failures.push(format!("{backend:?}: finish must receive the batch now, got {clocks:?}"));
        }

        let batched = open(backend);
        let installed = batched.store.set_source_mutation_observer(Some(Arc::new(ClockObserver { finished_at: finished_at.clone() })));
        assert!(installed, "the store must accept a source-mutation observer");
        finished_at.lock().unwrap().clear();
        let pair = [request_with(&batched, "aria-v2:evidence-1"), request_with(&batched, "aria-v2:evidence-2")];
        let outcome = batched.store.atomic_file_conflict_proposals(&pair, NOW + 7).unwrap();
        match outcome {
            AtomicConflictProposalBatchOutcome::Filed(items) => {
                if !matches!(items.as_slice(), [FiledConflictProposalOutcome::Created { .. }, FiledConflictProposalOutcome::Existing { .. }]) {
                    failures.push(format!("{backend:?}: the pair files as created then existing, got {items:?}"));
                }
            }
            other => failures.push(format!("{backend:?}: the two-request batch must file, got {other:?}")),
        }
        if finished_at.lock().unwrap().clone() != vec![NOW + 7] {
            failures.push(format!("{backend:?}: the two-request batch finishes with the batch now"));
        }
        let stamped: Vec<i64> = contradiction_tunnels(&batched).iter().map(|t| t.filed_at).collect();
        if stamped != vec![NOW + 7] {
            failures.push(format!("{backend:?}: the created edge is stamped with the batch now, got {stamped:?}"));
        }
    }
    assert!(failures.is_empty(), "observer clock mismatches:\n{}", failures.join("\n"));
}
