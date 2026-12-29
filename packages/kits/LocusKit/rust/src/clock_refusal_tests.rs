// codechi:test rit
use persistence_kit::error::StorageError;
use substrate_types::hlc::HLCError;

#[test]
fn clock_refusal_maps_counter_exhaustion() {
    let cases = [HLCError::CounterExhausted];
    for error in cases {
        match crate::inbound_sync::clock_refusal(error) {
            StorageError::ConstraintViolation { detail } => assert_eq!(
                detail,
                "R-295: the HLC counter is exhausted: the write is refused with nothing written"
            ),
            other => panic!("expected constraint violation, got {other:?}"),
        }
    }
    assert_eq!(
        crate::inbound_sync::CLOCK_EXHAUSTED_REFUSAL,
        "R-295: the HLC counter is exhausted: the write is refused with nothing written"
    );
}
