// codechi:test zit
//! CaptureChannel (bits 0-5) and ContentKind (bits 6-11) raw values and
//! field positions.

use locus_kit::drawer_operational::{CaptureChannel, ContentKind};

// ============================================================
// CaptureChannel (cookbook §2.4 bits 0-5)
// ============================================================

const CAPTURE_CHANNEL_TABLE: &[(CaptureChannel, i64)] = &[
    (CaptureChannel::Typed, 0),
    (CaptureChannel::Voiced, 1),
    (CaptureChannel::Ocr, 2),
    (CaptureChannel::ImportedFile, 3),
    (CaptureChannel::Sensor, 4),
    (CaptureChannel::Actuator, 5),
];

#[test]
fn capture_channel_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(channel, expected) in CAPTURE_CHANNEL_TABLE {
        if channel.raw_value() != expected {
            mismatches.push(format!(
                "CaptureChannel::{:?} expected raw={}, got {}",
                channel,
                expected,
                channel.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "CaptureChannel diverges from cookbook §2.4:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn capture_channel_field_position_bits_0_5() {
    // Round-trip every raw through encode-decode at the cookbook bit position.
    for &(channel, expected) in CAPTURE_CHANNEL_TABLE {
        let bitmap: i64 = expected; // bits 0-5
        let extracted = bitmap & 0x3F;
        assert_eq!(
            CaptureChannel::from_raw(extracted),
            channel,
            "bitmap={} should decode to {:?}",
            bitmap,
            channel
        );
    }
}

// ============================================================
// ContentKind (cookbook §2.4 bits 6-11)
// ============================================================

const CONTENT_KIND_TABLE: &[(ContentKind, i64)] = &[
    (ContentKind::Prose, 0),
    (ContentKind::Code, 1),
    (ContentKind::Transcript, 2),
    (ContentKind::List, 3),
    (ContentKind::StructuredJson, 4),
    (ContentKind::ImageCaption, 5),
    (ContentKind::FingerprintOnly, 6),
    (ContentKind::Dataset, 7),
];

#[test]
fn content_kind_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(kind, expected) in CONTENT_KIND_TABLE {
        if kind.raw_value() != expected {
            mismatches.push(format!(
                "ContentKind::{:?} expected raw={}, got {}",
                kind,
                expected,
                kind.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "ContentKind diverges from cookbook §2.4:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn content_kind_field_position_bits_6_11() {
    for &(kind, expected) in CONTENT_KIND_TABLE {
        let bitmap: i64 = expected << 6;
        let extracted = (bitmap >> 6) & 0x3F;
        assert_eq!(
            ContentKind::from_raw(extracted),
            kind,
            "bitmap={} ({} << 6) should decode to {:?}",
            bitmap,
            expected,
            kind
        );
    }
}
