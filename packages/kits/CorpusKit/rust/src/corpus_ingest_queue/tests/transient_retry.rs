// codechi:test zit
// transient_retry.rs: a transient ingest failure is retried in place and still lands.

use super::*;
use super::support::*;

/// SPEC § 11 (Contracts, idempotent at-least-once): a transient ingest failure is retried in place and still lands.
/// Swift twin: `CorpusIngestQueueTests.transientIngestFailureIsRetriedAndStillLands`.
#[test]
fn transient_ingest_failure_is_retried_and_still_lands() {
    let fixture = IngestFixture::new("corpus-transient-ingest-retry", false);
    let attempts = Arc::new(std::sync::Mutex::new(BTreeMap::<String, usize>::new()));
    let counted = Arc::clone(&attempts);
    fixture.corpus.arm_ingest_failure_hook(Some(Box::new(move |id: &str| {
        let mut counts = counted.lock().expect("attempt counts");
        let count = counts.entry(id.to_string()).or_default();
        *count += 1;
        if *count == 1 {
            return Err(());
        }
        Ok(())
    })));
    fixture.corpus.enqueue_ingest(
        "rhodium iridium platinum group metal catalyst",
        "retry-doc",
        1_700_000_000_000,
    ).expect("enqueue retry job");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 1);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done"]);
    assert_eq!(
        *attempts.lock().expect("attempt counts"),
        BTreeMap::from([("retry-doc".to_string(), 2)]),
        "the hook fails once per source, then succeeds on the in-place retry",
    );
    fixture.corpus.await_ingest_drain().expect("publish drained vectors");
    assert!(
        !fixture.corpus.recall("rhodium iridium catalyst", 5, 1_700_000_000_000)
            .expect("recall retried content").is_empty(),
        "at-least-once retry must land the job despite the injected transient failure",
    );
}
