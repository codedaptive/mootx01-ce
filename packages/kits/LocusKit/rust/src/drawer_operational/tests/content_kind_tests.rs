// codechi:test zit
use super::sample;
use crate::drawer_operational::ContentKind;

#[test]
fn content_kind_raw_values() {
    assert_eq!(ContentKind::Prose.raw_value(), 0);
    assert_eq!(ContentKind::Code.raw_value(), 1);
    assert_eq!(ContentKind::Transcript.raw_value(), 2);
    assert_eq!(ContentKind::List.raw_value(), 3);
    assert_eq!(ContentKind::StructuredJson.raw_value(), 4);
    assert_eq!(ContentKind::ImageCaption.raw_value(), 5);
    assert_eq!(ContentKind::FingerprintOnly.raw_value(), 6);
    assert_eq!(ContentKind::Dataset.raw_value(), 7);
}

#[test]
fn content_kind_roundtrip_8_cases() {
    for v in 0i64..=7 {
        assert_eq!(ContentKind::from_raw(v).raw_value(), v);
    }
}

#[test]
fn content_kind_reserved_falls_back_to_prose() {
    // Raws 8–63 are reserved per cookbook §2.4.
    assert_eq!(ContentKind::from_raw(8), ContentKind::Prose);
    assert_eq!(ContentKind::from_raw(63), ContentKind::Prose);
}

#[test]
fn content_kind_accessor_reads_bits_6_11() {
    let mut d = sample();
    d.operational_bitmap = ContentKind::Transcript.raw_value() << 6;
    assert_eq!(d.content_kind(), ContentKind::Transcript);
}
