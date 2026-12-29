// codechi:test rit
//! The generator-top refusal and negative-logical tests of `estate_clock`'s stamp seams.
use super::*;

#[test]
fn send_packed_hlc_carries_a_negative_generator_logical() {
    let mut generator = HLCGenerator::with_state(1, 10, -5);
    assert_eq!(send_packed_hlc(&mut generator, 0), Ok(HLC::new(11, 0, 1)));
    assert_eq!(send_packed_hlc(&mut generator, 0), Ok(HLC::new(11, 1, 1)));
}

#[test]
fn send_packed_hlc_refuses_at_the_top_and_keeps_the_generator() {
    let mut generator = HLCGenerator::with_state(1, i64::MAX, i32::MAX);
    assert_eq!(send_packed_hlc(&mut generator, 1000), Err(CorpusKitError::CounterExhausted));
    assert_eq!(generator.current_time(), HLC::new(i64::MAX, i32::MAX, 1));
}

#[test]
fn queue_stamp_refuses_at_the_top_and_keeps_the_queue_clock() {
    let clock = EstateClocks {
        chunk: Mutex::new(ChunkClock { seed: None, generator: None, pending_floor: None }),
        queue: Mutex::new(HLCGenerator::with_state(1, i64::MAX, i32::MAX)),
    };
    assert_eq!(clock.queue_stamp(1000), Err(CorpusKitError::CounterExhausted));
    assert_eq!(clock.queue.lock().unwrap().current_time(), HLC::new(i64::MAX, i32::MAX, 1));
    assert_eq!(clock.queue_stamp(1000), Err(CorpusKitError::CounterExhausted));
    assert_eq!(clock.queue.lock().unwrap().current_time(), HLC::new(i64::MAX, i32::MAX, 1));
}
