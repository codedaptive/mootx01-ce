// codechi:test rit
// on_encoded_ordering.rs: the `on_encoded` callback fires once per pass, before any terminal reply.

use super::*;
use super::support::*;

#[test]
fn on_encoded_fires_before_the_batch_is_replied() {
    let fixture = IngestFixture::new("corpus-callback-batch", false);
    let calls = record_encoded_calls(&fixture);
    fixture.corpus.enqueue_ingest_batch(&[
        ("alpha content one".into(), "src-A".into(), 1_000),
        ("beta content two".into(), "src-B".into(), 1_001),
    ]).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done", "done"]);
    assert_callback_before_replies(&calls, 2, 2);
}

#[test]
fn on_encoded_fires_before_the_batch_is_replied_on_the_serial_path() {
    let fixture = IngestFixture::new("corpus-callback-serial", false);
    let calls = record_encoded_calls(&fixture);
    fixture.corpus.arm_ingest_failure_hook(Some(Box::new(|_id: &str| Ok(()))));
    fixture.corpus.enqueue_ingest_batch(&[
        ("alpha content one".into(), "src-A".into(), 1_000),
        ("beta content two".into(), "src-B".into(), 1_001),
    ]).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done", "done"]);
    assert_callback_before_replies(&calls, 2, 2);
}

#[test]
fn on_encoded_fires_before_a_refused_job_is_replied() {
    let fixture = IngestFixture::new("corpus-callback-refused", true);
    let calls = record_encoded_calls(&fixture);
    fixture.corpus.enqueue_ingest("A document refused at the top of the clock.", "doc-refused", 1_000)
        .expect("enqueue");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 1);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked"]);
    assert_callback_before_replies(&calls, 1, 1);
}

#[test]
fn on_encoded_fires_before_an_empty_text_job_is_replied() {
    let fixture = IngestFixture::new("corpus-callback-empty", false);
    let calls = record_encoded_calls(&fixture);
    let jobs: Vec<Job> = [("src-ordinary", "ordinary text", 1_000), ("src-empty", "", 1_001)]
        .into_iter().map(|(id, text, now)| {
            IngestJob::new(id.into(), text.into(), now)
                .to_job(encode_stream_id(), fixture.corpus.estate_clocks().queue_stamp(now).expect("queue stamp"))
                .expect("encode job")
        }).collect();
    fixture.queue().send_batch(&jobs).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_callback_before_replies(&calls, 2, 2);
    let seen: std::collections::BTreeSet<String> = calls.lock().expect("encoded calls")
        .iter().flat_map(|(ids, _)| ids.iter().cloned()).collect();
    assert_eq!(seen, std::collections::BTreeSet::from(["src-ordinary".into(), "src-empty".into()]));
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done", "done"]);
}

#[test]
fn on_encoded_fires_before_an_all_empty_batch_is_replied() {
    let fixture = IngestFixture::new("corpus-callback-all-empty", false);
    let calls = record_encoded_calls(&fixture);
    let jobs: Vec<Job> = [("src-empty-A", 1_000), ("src-empty-B", 1_001)].into_iter().map(|(id, now)| {
        IngestJob::new(id.into(), String::new(), now)
            .to_job(encode_stream_id(), fixture.corpus.estate_clocks().queue_stamp(now).expect("queue stamp"))
            .expect("encode job")
    }).collect();
    fixture.queue().send_batch(&jobs).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_callback_before_replies(&calls, 2, 2);
    let seen: std::collections::BTreeSet<String> = calls.lock().expect("encoded calls")
        .iter().flat_map(|(ids, _)| ids.iter().cloned()).collect();
    assert_eq!(seen, std::collections::BTreeSet::from(["src-empty-A".into(), "src-empty-B".into()]));
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["done", "done"]);
}

#[test]
fn on_encoded_fires_before_an_undecodable_job_is_replied() {
    let fixture = IngestFixture::new("corpus-callback-undecodable", false);
    let calls = record_encoded_calls(&fixture);
    let ordinary = IngestJob::new("src-ordinary".into(), "ordinary text".into(), 1_000)
        .to_job(encode_stream_id(), fixture.corpus.estate_clocks().queue_stamp(1_000).expect("queue stamp"))
        .expect("encode job");
    let undecodable = Job {
        id: JobId(generate_job_id()),
        stream_id: encode_stream_id(),
        submitted_at: fixture.corpus.estate_clocks().queue_stamp(1_001).expect("queue stamp"),
        priority: 50,
        payload: b"not an ingest job".to_vec(),
        extensions: serde_json::Map::new(),
    };
    fixture.queue().send_batch(&[ordinary, undecodable]).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_callback_before_replies(&calls, 2, 1);
    assert_eq!(calls.lock().expect("encoded calls")[0].0, ["src-ordinary"]);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked", "done"]);
}

#[test]
fn on_encoded_is_skipped_for_an_all_undecodable_batch() {
    let fixture = IngestFixture::new("corpus-callback-all-undecodable", false);
    let calls = record_encoded_calls(&fixture);
    let jobs: Vec<Job> = [1_000, 1_001].into_iter().map(|now| Job {
        id: JobId(generate_job_id()),
        stream_id: encode_stream_id(),
        submitted_at: fixture.corpus.estate_clocks().queue_stamp(now).expect("queue stamp"),
        priority: 50,
        payload: b"not an ingest job".to_vec(),
        extensions: serde_json::Map::new(),
    }).collect();
    fixture.queue().send_batch(&jobs).expect("enqueue batch");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    assert_eq!(calls.lock().expect("encoded calls").len(), 0);
    assert_eq!(fixture.terminal_statuses(&encode_stream_id()), ["blocked", "blocked"]);
}

#[test]
fn on_encoded_fires_with_encoded_source_ids() {
    let fixture = IngestFixture::new("corpus-callback-source-ids", false);
    let calls = record_encoded_calls(&fixture);
    fixture.corpus.enqueue_ingest("alpha content one", "src-A", 1_000).expect("enqueue A");
    fixture.corpus.enqueue_ingest("beta content two", "src-B", 1_001).expect("enqueue B");

    assert_eq!(fixture.corpus.drain_ingest_queue_once().expect("drain pass"), 2);
    let seen: std::collections::BTreeSet<String> = calls.lock().expect("encoded calls")
        .iter().flat_map(|(ids, _)| ids.iter().cloned()).collect();
    assert_eq!(seen, std::collections::BTreeSet::from(["src-A".into(), "src-B".into()]));
}
