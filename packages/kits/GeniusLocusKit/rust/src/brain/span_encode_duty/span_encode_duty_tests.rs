// codechi:test rit
// brain/span_encode_duty/span_encode_duty_tests.rs — the duty's Rust-side unit
// tests (the Swift-side tests are the contract's three-test spec).
// Over 150 lines: the span-encode duty's Rust-side unit tests; the conversion splits a test file only past 300 lines.

use corpus_kit::encoder::spanner;
use substrate_kernel::int8_vec;

use super::encode_batch_with;
use corpus_kit::encoder::EncoderError;

use super::span_encode_test_support::{CountingEncoder, FakeContext, FakeEncoder, FakeWriter, Script, ScriptedEncoder};
use super::SpanEncodeFailureKind;

/// Liveness recheck: a drawer erased between the pending read and the
/// span write gets NO span rows and keeps bit 27 clear; its four
/// untouched siblings are encoded.
#[test]
fn in_flight_erase_skips_span_write_and_keeps_bit_clear() {
    let drawers: Vec<(String, String)> = (0..5)
        .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
        .collect();
    let context = FakeContext::new(drawers);
    context.erase_after_snapshot("d-2");
    let encoder = FakeEncoder::new();
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 4, "the four live drawers are encoded");
    assert_eq!(result.skipped, 1, "the erased drawer is skipped, not failed");
    assert_eq!(result.failed, 0);
    assert_eq!(writer.call_count(), 4, "no span write for the erased drawer");
    assert!(
        !writer.calls.lock().unwrap().iter().any(|(id, _)| id == "d-2"),
        "d-2 must have no span rows written"
    );
    assert!(!context.indexed_ids().contains(&"d-2".to_string()), "bit 27 stays clear on d-2");
}

/// Liveness recheck: a drawer rewritten between the pending read and the
/// span write gets no rows from the STALE text and keeps bit 27 clear
/// (the next pump encodes the current text).
#[test]
fn in_flight_rewrite_skips_stale_span_write() {
    let drawers = vec![
        ("d-1".to_string(), "alpha beta gamma delta epsilon zeta".to_string()),
        ("d-2".to_string(), "one two three four five six seven".to_string()),
    ];
    let context = FakeContext::new(drawers);
    context.rewrite_after_snapshot("d-2", "entirely different words now here");
    let encoder = FakeEncoder::new();
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 1);
    assert_eq!(result.encoded_source_ids, vec!["d-1".to_string()]);
    assert_eq!(result.skipped, 1, "the rewritten drawer is skipped this pump");
    assert_eq!(result.failed, 0);
    assert_eq!(writer.call_count(), 1);
    assert!(
        !writer.calls.lock().unwrap().iter().any(|(id, _)| id == "d-2"),
        "d-2 must not receive the stale span set"
    );
    assert!(!context.indexed_ids().contains(&"d-2".to_string()), "bit 27 stays clear on d-2");
}

#[test]
fn batch_is_one_publication() {
    let drawers: Vec<(String, String)> = (0..5)
        .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
        .collect();
    let context = FakeContext::new(drawers);
    let encoder = FakeEncoder::new();
    let writer = FakeWriter::new();
    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();
    assert_eq!(result.encoded, 5);
    let mut expected = vec!["begin"];
    expected.extend(std::iter::repeat("write").take(5));
    expected.push("end");
    assert_eq!(*writer.events.lock().unwrap(), expected);
}

#[test]
fn encode_five_drawers_sets_bit_and_writes_spans() {
    let drawers: Vec<(String, String)> = (0..5)
        .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
        .collect();
    let context = FakeContext::new(drawers.clone());
    let encoder = FakeEncoder::new();
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 5);
    assert_eq!(result.skipped, 0);
    assert_eq!(result.failed, 0);
    assert_eq!(result.encoded_source_ids, drawers.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>());
    // All five drawer IDs must have bit-27 set.
    let indexed = context.indexed_ids();
    for (id, _) in &drawers {
        assert!(indexed.contains(id), "drawer {id} must be indexed");
    }
    // Span rows must have been written for every drawer.
    assert_eq!(writer.call_count(), 5);
}

#[test]
fn encoder_none_returns_zero_and_no_writes() {
    let drawers = vec![
        ("d-1".to_string(), "some content".to_string()),
    ];
    let context = FakeContext::new(drawers);
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, None, &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 0);
    assert_eq!(result.skipped, 0);
    assert_eq!(result.failed, 0);
    assert_eq!(writer.call_count(), 0);
    assert!(context.indexed_ids().is_empty());
    assert!(result.encoded_source_ids.is_empty());
}

#[test]
fn spanner_words_splits_correctly() {
    let words = spanner::words("Hello, World! 42");
    assert_eq!(words, vec!["hello", "world", "42"]);
}

#[test]
fn quantize_zero_vector() {
    let (q, scale) = int8_vec::quantize(&[0.0, 0.0]);
    assert_eq!(q, vec![0, 0]);
    assert_eq!(scale, 1.0);
}

#[test]
fn quantize_round_trips_near_127() {
    let v = vec![1.0_f32, -1.0, 0.5, -0.5];
    let (q, scale) = int8_vec::quantize(&v);
    // max_abs = 1.0, scale = 1.0/127
    assert!(scale < 0.009, "scale should be ~1/127");
    assert_eq!(q[0], 127);
    assert_eq!(q[1], -127);
}

#[test]
fn batch_encodes_with_one_encoder_call() {
    let drawers: Vec<(String, String)> = (0..5)
        .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
        .collect();
    let context = FakeContext::new(drawers);
    let encoder = CountingEncoder::new();
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 5);
    assert_eq!(result.failed, 0);
    assert_eq!(encoder.calls(), 1, "the batch is one round trip through the encoder");
    assert_eq!(writer.call_count(), 5, "the vectors are dealt back to every drawer");
}

#[test]
fn batch_failure_falls_back_per_drawer() {
    let mut drawers: Vec<(String, String)> = (0..5)
        .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
        .collect();
    drawers[2].1 = "this drawer holds poison words for the encoder".to_string();
    let context = FakeContext::new(drawers);
    let encoder = CountingEncoder::new();
    let writer = FakeWriter::new();

    let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

    assert_eq!(result.encoded, 4, "the four clean drawers are encoded on their own");
    assert_eq!(result.failed, 1, "the poisoned drawer alone fails");
    assert_eq!(encoder.calls(), 6, "one batch call, then one call per drawer");
    assert!(!context.indexed_ids().contains(&"d-2".to_string()), "bit 27 stays clear for retry");
    assert!(!writer.calls.lock().unwrap().iter().any(|(id, _)| id == "d-2"));
    assert_eq!(writer.call_count(), 4);
}

#[test]
fn encode_batch_with_reports_the_first_failure_kind() {
    let rows = [
        ("inference failed", Script::Fail(EncoderError::InferenceFailed("x".into())), 0, 3, Some(SpanEncodeFailureKind::InferenceFailed)),
        ("load failed", Script::Fail(EncoderError::LoadFailed("x".into())), 0, 3, Some(SpanEncodeFailureKind::LoadFailed)),
        ("model unavailable", Script::Fail(EncoderError::ModelUnavailable("x".into())), 0, 3, Some(SpanEncodeFailureKind::LoadFailed)),
        (
            "tokenizer mismatch",
            Script::Fail(EncoderError::TokenizerMismatch { expected: "a".into(), actual: "b".into() }),
            0,
            3,
            Some(SpanEncodeFailureKind::LoadFailed),
        ),
        ("engine refused", Script::Fail(EncoderError::EngineRefused("x".into())), 0, 3, Some(SpanEncodeFailureKind::EngineRefused)),
        ("wrong vector count", Script::WrongCount, 0, 3, Some(SpanEncodeFailureKind::WrongVectorCount)),
        ("live", Script::Live, 3, 0, None),
    ];
    for (name, script, encoded, failed, first_failure) in rows {
        let drawers: Vec<(String, String)> = (0..3)
            .map(|i| (format!("d-{i}"), format!("hello world foo bar baz qux quux {i}")))
            .collect();
        let context = FakeContext::new(drawers);
        let encoder = ScriptedEncoder::new(script);
        let writer = FakeWriter::new();

        let result = encode_batch_with(&context, Some(&encoder), &writer, 64, None).unwrap();

        assert_eq!((result.encoded, result.failed, result.first_failure), (encoded, failed, first_failure), "{name}");
    }
}

struct GateEncoder {
    spec: corpus_kit::encoder::EncoderModelSpec,
    gate: crate::ForegroundGate,
    calls: std::sync::Mutex<usize>,
    ticket: std::sync::Mutex<Option<crate::ForegroundTicket>>,
    enter_on: Option<usize>,
    wrong_on: Option<usize>,
    fatal_on: Option<usize>,
}

impl corpus_kit::encoder::SpanEncoder for GateEncoder {
    fn spec(&self) -> &corpus_kit::encoder::EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![0.5, -0.5, 0.25, -0.25]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        if self.enter_on == Some(*calls) {
            *self.ticket.lock().unwrap() = Some(self.gate.enter());
        }
        if self.fatal_on == Some(*calls) {
            return Err(EncoderError::DeadlineExceeded("x".into()));
        }
        let count = if self.wrong_on == Some(*calls) { spans.len() - 1 } else { spans.len() };
        Ok(vec![vec![0.5, -0.5, 0.25, -0.25]; count])
    }
}

#[test]
fn encode_batch_with_gives_way_between_drawer_groups() {
    let rows: [(&str, bool, Option<usize>, Option<usize>, Option<usize>, (usize, usize, usize, bool), &[&str]); 5] = [
        ("gate never entered", false, None, None, None, (5, 0, 3, false), &["d-0", "d-1", "d-2", "d-3", "d-4"]),
        ("entered during call 1", false, Some(1), None, None, (0, 0, 1, true), &[]),
        ("busy before the batch", true, None, None, None, (0, 0, 0, true), &[]),
        ("entered in the per-drawer fallback", false, Some(2), Some(1), None, (0, 0, 2, true), &[]),
        ("lane-fatal on group 2", false, None, None, Some(2), (2, 0, 2, false), &["d-0", "d-1"]),
    ];
    for (name, busy_before, enter_on, wrong_on, fatal_on, expected, indexed) in rows {
        let drawers: Vec<(String, String)> = (0..5)
            .map(|i| (format!("d-{i}"), (0..33).map(|w| format!("d{i}w{w}")).collect::<Vec<_>>().join(" ")))
            .collect();
        let context = FakeContext::new(drawers);
        let writer = FakeWriter::new();
        let mut spec = FakeEncoder::new().spec;
        spec.window_words = 2;
        spec.max_spans = 64;
        let gate = crate::ForegroundGate::default();
        let encoder = GateEncoder { spec, gate: gate.clone(), calls: std::sync::Mutex::new(0),
            ticket: std::sync::Mutex::new(None), enter_on, wrong_on, fatal_on };
        let held = busy_before.then(|| gate.enter());

        let result = encode_batch_with(&context, Some(&encoder), &writer, 64, Some(&gate)).unwrap();

        let calls = *encoder.calls.lock().unwrap();
        assert_eq!((result.encoded, result.failed, calls, result.gave_way), expected, "{name}");
        assert_eq!(context.indexed_ids(), indexed, "{name}");
        let written: Vec<String> = writer.calls.lock().unwrap().iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(written, indexed, "{name}");
        drop(held);
    }
}
