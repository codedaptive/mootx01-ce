// codechi:test rit
// stamp_tests.rs: the chunk and queue stamp tests: unseeded refusal, clamping, carry, exhaustion and the queue clock.

use super::test_support::{clock, probe};
use super::*;

#[test]
fn unseeded_chunk_clock_is_invalid_configuration() {
    let clock = clock();
    for count in [0, 1] {
        let mut chunks: Vec<_> = (0..count).map(|_| probe()).collect();
        assert!(matches!(
            clock.stamp_chunks(&mut chunks, 1000),
            Err(CorpusKitError::InvalidConfiguration(message)) if message == "chunk clock has no storage seed"
        ), "unseeded call with {count} chunks must be InvalidConfiguration");
    }
}

#[test]
fn public_chunker_clamps_negative_instant() {
    // The generator sits below the instant, so an unclamped send would emit physical -5.
    let mut generator = HLCGenerator::with_state(1, -10, 0);
    let chunks = crate::chunker::chunk("x", "negative", crate::chunker::ChunkerConfiguration::default(), &mut generator, -5)
        .expect("a negative instant is clamped, not refused");
    assert_eq!(chunks[0].hlc, HLC::new(0, 0, 1));
}

#[test]
fn exhausted_physical_time_fails_and_leaves_the_clock_unchanged() {
    let clock = clock();
    clock.install_seed(None).unwrap();
    // 65,536 stamps fill the logical field at i64::MAX; the next carry has no physical room.
    // The chunks are clones of one probe, so its content-addressed id is derived once.
    let unstamped = probe();
    let mut chunks = vec![unstamped.clone(); 65_537];
    assert!(matches!(
        clock.stamp_chunks(&mut chunks, i64::MAX),
        Err(CorpusKitError::CounterExhausted)
    ));
    assert!(chunks.iter().all(|chunk| chunk.hlc == unstamped.hlc), "a failed call must leave its chunks unstamped");
    // The failed call committed nothing and left the lock unpoisoned: the
    // clock is unchanged, so its unseeded generator still starts fresh. This
    // is not a claim that a clock which reached the limit can stamp again.
    let mut next = [probe()];
    clock.stamp_chunks(&mut next, 1000).unwrap();
    assert_eq!(next[0].hlc, HLC::new(1000, 0, 1), "a failed call must leave the clock unchanged");
}

// HLCGenerator::send carries its largest i32 logical count to the next physical time.
#[test]
fn send_packed_hlc_carries_when_the_generator_counter_is_at_i32_max() {
    let mut generator = HLCGenerator::with_state(1, 10, i32::MAX);
    assert_eq!(send_packed_hlc(&mut generator, 0), Ok(HLC::new(11, 0, 1)));
    // The carry reset the generator to (11, 0): the next send at the same instant is (11, 1).
    assert_eq!(send_packed_hlc(&mut generator, 0), Ok(HLC::new(11, 1, 1)));
}

// At the true top the carry needs physical time past i64::MAX. The seam refuses with
// CounterExhausted and leaves the caller's generator as it was, so a retry is refused the same way.
#[test]
fn send_packed_hlc_refuses_at_the_true_top_and_leaves_the_generator_unchanged() {
    let mut generator = HLCGenerator::with_state(1, i64::MAX, 65_535);
    let before = generator.current_time();
    assert_eq!(send_packed_hlc(&mut generator, 0), Err(CorpusKitError::CounterExhausted));
    assert_eq!(generator.current_time(), before, "a refused stamp must not advance the generator");
    assert_eq!(send_packed_hlc(&mut generator, 0), Err(CorpusKitError::CounterExhausted));
    assert_eq!(generator.current_time(), before);
}

/// The chunk clock's refusal is permanent: a queued write that meets it is replied Blocked at
/// once, not deferred as a busy store. Only CounterExhausted is a permanent refusal, and the busy
/// classifier must not claim it.
#[test]
fn counter_exhausted_is_a_permanent_refusal_and_not_a_busy_store() {
    assert!(CorpusKitError::CounterExhausted.is_permanent_refusal());
    assert!(!CorpusKitError::CounterExhausted.is_store_busy());
    assert!(!CorpusKitError::StoreUnavailable("database is locked".into()).is_permanent_refusal());
}

#[test]
fn queue_clock_is_plain_full_width_send_independent_of_chunks() {
    let clock = clock();
    let mut reference = HLCGenerator::new(1);
    for now in std::iter::once(-5).chain(std::iter::repeat_n(1000, 65_538)) {
        assert_eq!(clock.queue_stamp(now).unwrap(), reference.send(now).unwrap());
    }
    let tail = clock.queue_stamp(1000).unwrap();
    assert_eq!(tail.physical_time, 1000);
    assert!(tail.logical_count > 65535);
    assert!(clock.chunk.lock().unwrap().seed.is_none());
}
