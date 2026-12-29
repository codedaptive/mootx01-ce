// codechi:test zit
// refused_at_the_top.rs: queued, batch and import writes refused at the clock top are blocked once.

use super::*;
use super::support::*;

/// Gate G5, serial Corpus twin. The transient-failure hook selects the serial path and counts
/// its sole attempt without injecting a failure. The clock refuses naturally at the raw top row;
/// the terminal signal is Blocked and the source is recorded with CounterExhausted.
#[test]
fn queued_write_refused_at_the_top_is_blocked_once_and_not_retried() {
    use std::sync::atomic::AtomicUsize;

    let fixture = IngestFixture::new("corpus-refused-once", true);
    let attempts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&attempts);
    fixture.corpus.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })));
    fixture
        .corpus
        .enqueue_ingest("A document refused at the top of the clock.", "doc-refused", 1_000)
        .expect("enqueue");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 1);
    assert_eq!(attempts.load(Ordering::SeqCst), 1, "a permanent refusal is not retried");
    assert_eq!(
        fixture.corpus.ingest_queue_depth().expect("queue depth"),
        (0, 0),
        "the job is replied, so it is off the queue"
    );
    assert_eq!(
        fixture.corpus.ingest_refused_content().expect("refused content"),
        std::collections::BTreeMap::from([("doc-refused".to_string(), CorpusKitError::CounterExhausted)]),
    );
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked"]);
    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("second drain pass"), 0);
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.chunk_count(), 1, "the refused document was not written");
}

/// Gate G5, batch twin. The fast path fails on its first source, then each job receives one
/// per-job fallback attempt. Those permanent refusals are not retried: the source preparation
/// probe counts two attempts for the first source (batch + fallback), one for every other source.
#[test]
fn batch_refused_at_the_top_blocks_each_job_once_and_writes_nothing() {
    let fixture = IngestFixture::new("corpus-refused-batch", true);
    let attempts = Arc::new(std::sync::Mutex::new(BTreeMap::<String, usize>::new()));
    let counted = Arc::clone(&attempts);
    let _probe = IngestAttemptProbe::new(move |id| {
        *counted.lock().expect("attempt counts").entry(id.to_string()).or_default() += 1;
        Ok(())
    });
    let sources = ["doc-batch-1", "doc-batch-2", "doc-batch-3"];
    for source in sources {
        fixture
            .corpus
            .enqueue_ingest("A batch document refused at the top.", source, 1_000)
            .expect("enqueue");
    }

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), sources.len());
    assert_eq!(fixture.corpus.ingest_queue_depth().expect("queue depth"), (0, 0));
    assert_eq!(
        fixture.corpus.ingest_refused_content().expect("refused content"),
        sources
            .iter()
            .map(|source| (source.to_string(), CorpusKitError::CounterExhausted))
            .collect::<std::collections::BTreeMap<_, _>>(),
        "each job is recorded once, with the refusal"
    );
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked", "blocked", "blocked"]);
    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("second drain pass"), 0);
    assert_eq!(*attempts.lock().expect("attempt counts"), BTreeMap::from([
        (sources[0].to_string(), 2),
        (sources[1].to_string(), 1),
        (sources[2].to_string(), 1),
    ]));
    assert_eq!(fixture.chunk_count(), 1, "only the raw top row is in the estate");
}

/// G5: real import jobs take the sharded batch path and per-job fallback at the true clock top.
/// Counting source preparation proves each fallback refuses once, without selecting a serial
/// test branch; the first source has one additional attempt in the failed batch fast path.
#[test]
fn import_refused_at_the_top_blocks_each_job_once_and_writes_nothing() {
    let fixture = IngestFixture::new("corpus-refused-import", true);
    let sources = ["doc-import-1", "doc-import-2"];
    let attempts = Arc::new(std::sync::Mutex::new(BTreeMap::<String, usize>::new()));
    let counted = Arc::clone(&attempts);
    let _probe = IngestAttemptProbe::new(move |id| {
        *counted.lock().expect("attempt counts").entry(id.to_string()).or_default() += 1;
        Ok(())
    });
    let items: Vec<_> = sources.iter()
        .map(|id| ("An import document refused at the top.".into(), id.to_string(), 1_000))
        .collect();
    fixture.corpus.enqueue_ingest_batch_import(&items).expect("enqueue actual import jobs");
    assert_eq!(fixture.drain_import_once(), sources.len());
    assert_eq!(fixture.corpus.import_queue_depth().expect("import depth"), (0, 0));
    assert_eq!(fixture.terminal_statuses(&import_stream_id()), ["blocked", "blocked"]);
    assert_eq!(fixture.corpus.ingest_refused_content().expect("import refusals"), sources.iter()
        .map(|id| (id.to_string(), CorpusKitError::CounterExhausted)).collect());
    assert_eq!(fixture.drain_import_once(), 0);
    assert_eq!(*attempts.lock().expect("attempt counts"), BTreeMap::from([
        (sources[0].to_string(), 2),
        (sources[1].to_string(), 1),
    ]));
    assert_eq!(fixture.chunk_count(), 1, "only the raw top row is stored");
}
