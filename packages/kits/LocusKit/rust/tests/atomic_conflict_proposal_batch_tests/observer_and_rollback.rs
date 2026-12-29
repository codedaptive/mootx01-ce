// codechi:test rit
//! g8 and the error-rollback gate: an empty batch opens no session, and an
//! observer finish fault rolls the batch back.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use locus_kit::drawer_store::AtomicConflictProposalBatchOutcome;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::{RowStore, StorageRow};

use super::support::{
    BACKENDS, Fixture, NOW, contradiction_tunnels, created, open_fixture, request, tunnel_between,
};

/// Counts source-transaction sessions. With `finish_conflicts`, each session fails
/// at finish with a storage conflict, which rolls the whole source transaction back.
struct SessionObserver {
    sessions: Arc<AtomicUsize>,
    finish_conflicts: bool,
}

struct QuietSession {
    finish_conflicts: bool,
}

impl SourceMutationObserver for SessionObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        self.sessions.fetch_add(1, Ordering::SeqCst);
        Arc::new(QuietSession { finish_conflicts: self.finish_conflicts })
    }
}

impl SourceMutationSession for QuietSession {
    fn observe(&self, _before: Option<&StorageRow>, _after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        Ok(())
    }

    fn finish(&self, _rows: &Arc<dyn RowStore>, _now: i64) -> StorageResult<()> {
        if self.finish_conflicts {
            return Err(StorageError::TransactionConflict { detail: "injected conflict at commit".to_owned() });
        }
        Ok(())
    }
}

/// Installs the counting observer on the fixture's store and returns its session count.
fn install_observer(fixture: &Fixture, finish_conflicts: bool) -> Arc<AtomicUsize> {
    let sessions = Arc::new(AtomicUsize::new(0));
    let observer = SessionObserver { sessions: sessions.clone(), finish_conflicts };
    assert!(fixture.store.set_source_mutation_observer(Some(Arc::new(observer))), "the store must accept a source-mutation observer");
    sessions
}

/// G8: an empty batch opens no source transaction and writes nothing. A one-request
/// batch opens exactly one, so the zero is not an unwired observer.
#[test]
fn g8_empty_batch() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let sessions = install_observer(&fixture, false);

        let outcome = fixture.store.atomic_file_conflict_proposals(&[], NOW + 1).unwrap();
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![]), "{backend:?}");
        assert_eq!(sessions.load(Ordering::SeqCst), 0, "an empty batch opens no session on {backend:?}");
        assert!(contradiction_tunnels(&fixture).is_empty());

        let [a, b, _, _] = &fixture.drawers;
        fixture.store.atomic_file_conflict_proposals(&[request(a, b, "evidence-1")], NOW + 2).unwrap();
        assert_eq!(sessions.load(Ordering::SeqCst), 1, "a one-request batch opens one session on {backend:?}");
    }
}

/// An observer finish conflict before commit remains an error, never a `Stale`
/// answer. Both inserts roll back, and the same batch files cleanly once the
/// observer is removed.
// Twin by name: AtomicConflictProposalBatchTests.storage_fault_rolls_back_and_throws (R-14).
#[test]
fn storage_fault_rolls_back_and_throws() {
    for backend in BACKENDS {
        let fixture = open_fixture(backend);
        let [a, b, c, d] = &fixture.drawers;
        let batch = [request(a, b, "evidence-1"), request(c, d, "evidence-1")];
        install_observer(&fixture, true);

        let result = fixture.store.atomic_file_conflict_proposals(&batch, NOW + 1);
        assert!(result.is_err(), "a commit-time storage conflict must be an error on {backend:?}; got {result:?}");
        assert!(contradiction_tunnels(&fixture).is_empty(), "the failed commit must roll back both inserts on {backend:?}");

        fixture.store.set_source_mutation_observer(None);
        let outcome = fixture.store.atomic_file_conflict_proposals(&batch, NOW + 2).unwrap();
        let (t1, t2) = (tunnel_between(&fixture, a, b), tunnel_between(&fixture, c, d));
        assert_eq!(outcome, AtomicConflictProposalBatchOutcome::Filed(vec![created(&t1), created(&t2)]), "{backend:?}");
    }
}
