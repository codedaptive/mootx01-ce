// codechi:test zit
use super::*;
use super::format_thousands::format_thousands;

// Thousands formatter
#[test]
fn format_thousands_zero() {
    assert_eq!(format_thousands(0), "0");
}

#[test]
fn format_thousands_small() {
    assert_eq!(format_thousands(800), "800");
}

#[test]
fn format_thousands_four_digits() {
    assert_eq!(format_thousands(1200), "1,200");
}

#[test]
fn format_thousands_seven_digits() {
    assert_eq!(format_thousands(1234567), "1,234,567");
}

// Rounding: half away from zero, integer arithmetic.

#[test]
fn rounding_33_percent() {
    // original=3, distilled=2 -> saved=1 -> 1*100/3 = 33.33 -> 33
    let s = measure_distilled_savings(3, 2, None);
    assert_eq!(s.saved_percent, 33);
}

#[test]
fn rounding_67_percent() {
    // original=3, distilled=1 -> saved=2 -> 2*100/3 = 66.67 -> 67
    let s = measure_distilled_savings(3, 1, None);
    assert_eq!(s.saved_percent, 67);
}

#[test]
fn rounding_negative_50_percent() {
    // original=2, distilled=3 -> saved=-1 -> -1*100/2 = -50
    let s = measure_distilled_savings(2, 3, None);
    assert_eq!(s.saved_percent, -50);
}

#[test]
fn rounding_half_rounds_up() {
    // original=200, distilled=199 -> saved=1 -> 1*100/200 = 0.5 -> rounds to 1
    let s = measure_distilled_savings(200, 199, None);
    assert_eq!(s.saved_percent, 1);
}

#[test]
fn rounding_negative_half_rounds_away() {
    // original=200, distilled=201 -> saved=-1 -> -0.5 -> rounds to -1
    let s = measure_distilled_savings(200, 201, None);
    assert_eq!(s.saved_percent, -1);
}

// Serialisation: skim absent means no "skim" key in JSON output.
#[test]
fn skim_absent_no_skim_key_in_json() {
    let s = measure_distilled_savings(1000, 800, None);
    assert!(s.skim.is_none());
    let json = serde_json::to_string(&s).expect("serialise");
    assert!(
        !json.contains("\"skim\""),
        "skim key must be absent when skim is None, got: {json}"
    );
}

// Round-trip with skim.
#[test]
fn round_trip_with_skim() {
    let s = measure_distilled_savings(2000, 1200, Some(700));
    let json = serde_json::to_string(&s).expect("serialise");
    let back: DistilledSavings = serde_json::from_str(&json).expect("deserialise");
    assert_eq!(s, back);
}

// Round-trip without skim.
#[test]
fn round_trip_without_skim() {
    let s = measure_distilled_savings(2000, 1200, None);
    let json = serde_json::to_string(&s).expect("serialise");
    let back: DistilledSavings = serde_json::from_str(&json).expect("deserialise");
    assert_eq!(s, back);
}
