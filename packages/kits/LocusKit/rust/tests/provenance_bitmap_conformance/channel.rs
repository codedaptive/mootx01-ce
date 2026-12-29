// codechi:test zit
//! Channel (cookbook §2.5 bits 6-11).

use locus_kit::provenance::Channel;

// ============================================================
// Channel (cookbook §2.5 bits 6-11)
// ============================================================

const CHANNEL_TABLE: &[(Channel, i64)] = &[
    (Channel::UiTyped, 0),
    (Channel::UiVoiced, 1),
    (Channel::McpAgent, 2),
    (Channel::FileImport, 3),
    (Channel::ApiGrounding, 4),
    (Channel::FederationInbound, 5),
    (Channel::DreamProposal, 6),
    (Channel::DreamAssociation, 7),
    (Channel::DreamMiningResult, 8),
    (Channel::DeviceSensor, 15),
    (Channel::ActuatorOutcome, 16),
];

#[test]
fn channel_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(channel, expected) in CHANNEL_TABLE {
        if channel.raw_value() != expected {
            mismatches.push(format!(
                "Channel::{:?} expected raw={}, got {}",
                channel,
                expected,
                channel.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Channel diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn channel_field_position_bits_6_11() {
    for &(channel, expected) in CHANNEL_TABLE {
        let bitmap: i64 = expected << 6;
        let extracted = (bitmap >> 6) & 0x3F;
        assert_eq!(
            Channel::from_raw(extracted),
            channel,
            "provenance={} ({} << 6) should decode to {:?}",
            bitmap,
            expected,
            channel
        );
    }
}
