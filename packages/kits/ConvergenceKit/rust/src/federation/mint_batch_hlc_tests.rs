// codechi:test rit
use super::mint_batch_hlc::mint_batch_hlc;
use crate::record::PackedHLC;
use crate::types::SyncError;
use std::sync::Mutex;
use substrate_types::hlc::{HLCGenerator, HLC};

#[test]
fn mint_batch_hlc_refusal_is_hlc_counter_exhausted_and_leaves_generator() {
    let generator = Mutex::new(HLCGenerator::with_state(3, i64::MAX, i32::MAX));

    assert_eq!(mint_batch_hlc(&generator, 1_000), Err(SyncError::HlcCounterExhausted));
    assert_eq!(generator.lock().unwrap().current_time(), HLC {
        physical_time: i64::MAX,
        logical_count: i32::MAX,
        node_id: 3,
    });
}

#[test]
fn mint_batch_hlc_stamps_from_the_generator() {
    let generator = Mutex::new(HLCGenerator::with_state(5, 1_000, 3));

    assert_eq!(mint_batch_hlc(&generator, 500).unwrap(), PackedHLC {
        physical_time: 1_000,
        logical_count: 4,
        node_id: 5,
    });
    assert_eq!(generator.lock().unwrap().current_time(), HLC {
        physical_time: 1_000,
        logical_count: 4,
        node_id: 5,
    });
}
