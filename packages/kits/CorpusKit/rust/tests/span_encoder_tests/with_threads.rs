// codechi:test zit
// ProviderSpanEncoder::with_threads: chunks run on several threads, vectors come back in input order.
use std::sync::Mutex;

use corpus_kit::encoder::{EncoderError, ProviderSpanEncoder, SpanEncoder};

use super::support::*;

/// `with_threads`: the chunks run on more than one thread and the vectors
/// come back in input order, equal to the one-thread run; a failing chunk
/// surfaces as that chunk's error.
#[test]
fn threaded_encode_spans_keeps_order_and_matches_one_thread() {
    let spans: Vec<String> = (0..9).map(|i| format!("span number {i}")).collect();
    let refs: Vec<&str> = spans.iter().map(String::as_str).collect();

    let one = ProviderSpanEncoder::new(
        spec(8, "query: ", "passage: "),
        Box::new(ThreadRecordingSeam { threads: Mutex::new(Vec::new()), dim: 8 }),
        2,
    );
    assert_eq!(one.threads(), 1);
    let sequential = one.encode_spans(&refs).expect("encode");

    let seam = Box::new(ThreadRecordingSeam { threads: Mutex::new(Vec::new()), dim: 8 });
    let four = ProviderSpanEncoder::new(spec(8, "query: ", "passage: "), seam, 2).with_threads(4);
    assert_eq!(four.threads(), 4);
    let threaded = four.encode_spans(&refs).expect("encode");
    assert_eq!(threaded, sequential, "thread count changes the clock, never a vector");

    let refused = ["ok", "ok", "fail", "ok", "ok", "ok"];
    let err = four.encode_spans(&refused).expect_err("the failing chunk's error surfaces");
    assert_eq!(err, EncoderError::InferenceFailed("seam refused the chunk".into()));
}

/// Five chunks over four workers overlap: more than one thread is seen.
#[test]
fn threaded_encode_spans_runs_chunks_on_more_than_one_thread() {
    let spans: Vec<String> = (0..10).map(|i| format!("span number {i}")).collect();
    let refs: Vec<&str> = spans.iter().map(String::as_str).collect();
    let seen = std::sync::Arc::new(Mutex::new(Vec::new()));
    struct Sharing(std::sync::Arc<Mutex<Vec<std::thread::ThreadId>>>, ThreadRecordingSeam);
    impl corpus_kit::encoder::SpanInference for Sharing {
        fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
            self.0.lock().unwrap().push(std::thread::current().id());
            self.1.pooled_batch(texts)
        }
    }
    let encoder = ProviderSpanEncoder::new(
        spec(8, "query: ", "passage: "),
        Box::new(Sharing(seen.clone(), ThreadRecordingSeam { threads: Mutex::new(Vec::new()), dim: 8 })),
        2,
    )
    .with_threads(4);
    encoder.encode_spans(&refs).expect("encode");
    let ids = seen.lock().unwrap().clone();
    assert_eq!(ids.len(), 5, "one seam call per chunk");
    let distinct: std::collections::HashSet<std::thread::ThreadId> = ids.into_iter().collect();
    assert!(distinct.len() > 1, "four workers over five chunks must overlap");
}
