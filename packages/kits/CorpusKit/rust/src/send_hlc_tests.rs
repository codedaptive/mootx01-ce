// codechi:test rit
use super::*;
use crate::error::CorpusKitError;
use substrate_types::hlc::{HLCGenerator, HLC};

#[test]
fn send_hlc_refuses_at_the_top_and_keeps_the_generator() {
    let mut generator = HLCGenerator::with_state(1, i64::MAX, i32::MAX);
    assert_eq!(send_hlc(&mut generator, 1000), Err(CorpusKitError::CounterExhausted));
    assert_eq!(generator.current_time(), HLC::new(i64::MAX, i32::MAX, 1));
    assert_eq!(send_hlc(&mut generator, 1000), Err(CorpusKitError::CounterExhausted));
    assert_eq!(generator.current_time(), HLC::new(i64::MAX, i32::MAX, 1));
}

#[test]
fn send_hlc_returns_the_generator_stamp() {
    let mut generator = HLCGenerator::with_state(1, 1000, 5);
    assert_eq!(send_hlc(&mut generator, 1000), Ok(HLC::new(1000, 6, 1)));
    assert_eq!(send_hlc(&mut generator, 2000), Ok(HLC::new(2000, 0, 1)));

    let mut generator = HLCGenerator::with_state(1, 10, i32::MAX);
    assert_eq!(send_hlc(&mut generator, 0), Ok(HLC::new(11, 0, 1)));
}
