// codechi:test rit
//! The source-mutation observer sees the caller's `now` in `observe` and `finish`.

use std::sync::{Arc, Mutex};

use locus_kit::estate::Estate;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::error::StorageResult;
use persistence_kit::{RowStore, StorageRow};

use super::support::{NOW, PROVISIONED_AT, frame, open};

/// Records the `now` each observed write and each finished session carries.
#[derive(Default)]
struct NowLog {
    observed: Mutex<Vec<i64>>,
    finished: Mutex<Vec<i64>>,
}

struct NowSession {
    log: Arc<NowLog>,
}

impl SourceMutationSession for NowSession {
    fn observe(&self, _before: Option<&StorageRow>, _after: Option<&StorageRow>, _rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()> {
        self.log.observed.lock().unwrap().push(now);
        Ok(())
    }

    fn finish(&self, _rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()> {
        self.log.finished.lock().unwrap().push(now);
        Ok(())
    }
}

struct NowObserver {
    log: Arc<NowLog>,
}

impl SourceMutationObserver for NowObserver {
    fn session(&self) -> Arc<dyn SourceMutationSession> {
        Arc::new(NowSession { log: self.log.clone() })
    }
}

/// An estate whose source writes are observed, with the observer's log returned.
fn observed() -> (Estate, Arc<NowLog>) {
    let (estate, store) = open();
    let log = Arc::new(NowLog::default());
    let backing = store.storage().expect("storage must be available");
    assert!(estate.install_source_mutation_observer(&backing, Arc::new(NowObserver { log: log.clone() })));
    (estate, log)
}

#[test]
fn capture_observer_uses_caller_now() {
    let (estate, log) = observed();
    estate.capture(frame("observed note", "Desk"), NOW).expect("capture");

    let observed = log.observed.lock().unwrap().clone();
    let finished = log.finished.lock().unwrap().clone();
    assert!(!observed.is_empty(), "the observer saw the drawer write");
    assert!(!finished.is_empty(), "the observer finished the capture's session");
    assert!(
        observed.iter().chain(finished.iter()).all(|&now| now == NOW),
        "observe and finish receive the supplied now {NOW}: observed {observed:?}, finished {finished:?}"
    );
}

#[test]
fn capture_batch_observer_uses_caller_now() {
    let (estate, log) = observed();
    let mut dated = frame("observed two", "Desk");
    dated.capture_date = Some(PROVISIONED_AT);
    estate
        .capture_batch(vec![frame("observed one", "Desk"), dated, frame("observed three", "Desk")], NOW)
        .expect("batch");

    let observed = log.observed.lock().unwrap().clone();
    let finished = log.finished.lock().unwrap().clone();
    assert_eq!(observed, vec![NOW; 3], "three observes at the batch now, whatever a row's capture date");
    assert_eq!(finished, vec![NOW], "one finish at the batch now");
}
