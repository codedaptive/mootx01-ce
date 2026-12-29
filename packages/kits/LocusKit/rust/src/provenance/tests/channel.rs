// codechi:test zit
use crate::provenance::Channel;

// --- Channel raw values (cookbook §2.5 bits 6-11) ---

#[test]
fn channel_raw_values() {
    assert_eq!(Channel::UiTyped.raw_value(), 0);
    assert_eq!(Channel::UiVoiced.raw_value(), 1);
    assert_eq!(Channel::McpAgent.raw_value(), 2);
    assert_eq!(Channel::FileImport.raw_value(), 3);
    assert_eq!(Channel::ApiGrounding.raw_value(), 4);
    assert_eq!(Channel::FederationInbound.raw_value(), 5);
    assert_eq!(Channel::DreamProposal.raw_value(), 6);
    assert_eq!(Channel::DreamAssociation.raw_value(), 7);
    assert_eq!(Channel::DreamMiningResult.raw_value(), 8);
    assert_eq!(Channel::DeviceSensor.raw_value(), 15);
    assert_eq!(Channel::ActuatorOutcome.raw_value(), 16);
}

#[test]
fn channel_reserved_gaps_fall_back() {
    // Raws 9–14 + 17–63 are reserved per cookbook §2.5.
    for v in 9i64..=14 {
        assert_eq!(Channel::from_raw(v), Channel::UiTyped);
    }
    assert_eq!(Channel::from_raw(17), Channel::UiTyped);
    assert_eq!(Channel::from_raw(63), Channel::UiTyped);
}
