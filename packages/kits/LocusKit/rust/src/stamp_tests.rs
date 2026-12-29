// codechi:test rit
use substrate_types::hlc::HLCGenerator;

use crate::error::LocusKitError;

#[test]
fn stamp_refuses_exhausted_counter() {
    for now in [0, i64::MAX] {
        let mut generator = HLCGenerator::with_state(1, i64::MAX, i32::MAX);
        assert!(
            matches!(super::stamp(&mut generator, now), Err(LocusKitError::HlcCounterExhausted)),
            "now = {now}"
        );
    }
}
