// codechi:test zit
use super::sample;
use crate::drawer_operational::CaptureChannel;

#[test]
fn capture_channel_raw_values() {
    assert_eq!(CaptureChannel::Typed.raw_value(), 0);
    assert_eq!(CaptureChannel::Voiced.raw_value(), 1);
    assert_eq!(CaptureChannel::Ocr.raw_value(), 2);
    assert_eq!(CaptureChannel::ImportedFile.raw_value(), 3);
    assert_eq!(CaptureChannel::Sensor.raw_value(), 4);
    assert_eq!(CaptureChannel::Actuator.raw_value(), 5);
}

#[test]
fn capture_channel_roundtrip_6_cases() {
    for v in 0i64..=5 {
        assert_eq!(CaptureChannel::from_raw(v).raw_value(), v);
    }
}

#[test]
fn capture_channel_reserved_falls_back_to_typed() {
    // Raws 6–63 are reserved per cookbook §2.4.
    assert_eq!(CaptureChannel::from_raw(6), CaptureChannel::Typed);
    assert_eq!(CaptureChannel::from_raw(63), CaptureChannel::Typed);
    assert_eq!(CaptureChannel::from_raw(-1), CaptureChannel::Typed);
}

#[test]
// The accessor reads a 6-bit field from bits 0-5.
fn capture_channel_accessor_reads_low_nibble() {
    let mut d = sample();
    d.operational_bitmap = CaptureChannel::Ocr.raw_value();
    assert_eq!(d.capture_channel(), CaptureChannel::Ocr);
    // High bits don't leak in.
    d.operational_bitmap |= 1 << 30;
    assert_eq!(d.capture_channel(), CaptureChannel::Ocr);
}
