// codechi:test rit
use convergence_kit::SyncValueBox;
use persistence_kit::TypedValue;

use super::support::*;

// ── timestamp unit: TypedValue is milliseconds, SyncValueBox is seconds ──
//
// PersistenceKit's TypedValue::Timestamp is epoch milliseconds. SyncValueBox::Timestamp
// and the wire payload are epoch seconds in -2^53 ..= 2^53. Outbound conversion divides
// by 1000 and truncates toward zero. Inbound conversion checks the seconds against the
// same range before it multiplies by 1000, and refuses with SyncError::DecodingFailure.
// The vectors are in timestamp-unit-vectors.json at the zone root, which the Swift port
// reads too. The wire test names are the snake_case twins of the Swift tests in
// TimestampRangeVectorTests.swift. The programmatic-box and round-trip tests in this
// file have no Swift twin: Swift keeps an instant as a Date, so it has no Int64
// seconds box to construct past the range.

/// The shared timestamp unit vectors. Both ports read this one file.
const UNIT_VECTORS: &str = include_str!("../../../timestamp-unit-vectors.json");

fn unit_vectors() -> serde_json::Value {
    serde_json::from_str(UNIT_VECTORS).expect("timestamp-unit-vectors.json must parse")
}

/// The vector list under `key`. A missing key fails the test.
fn vectors<'a>(doc: &'a serde_json::Value, key: &str) -> &'a [serde_json::Value] {
    doc[key]
        .as_array()
        .unwrap_or_else(|| panic!("fixture key `{key}` must be an array"))
        .as_slice()
}

fn name_of(vector: &serde_json::Value) -> &str {
    vector["name"].as_str().unwrap_or("unnamed")
}

fn i64_field(vector: &serde_json::Value, key: &str) -> i64 {
    vector[key]
        .as_i64()
        .unwrap_or_else(|| panic!("vector `{}` must have integer `{key}`", name_of(vector)))
}

fn str_field<'a>(vector: &'a serde_json::Value, key: &str) -> &'a str {
    vector[key]
        .as_str()
        .unwrap_or_else(|| panic!("vector `{}` must have string `{key}`", name_of(vector)))
}

/// Each `wireToMillis` vector decodes from its raw text, and the inbound conversion
/// yields the milliseconds it names.
#[test]
fn timestamp_unit_wire_accepts_fixture() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "wireToMillis") {
        let wire = str_field(vector, "wire");
        let boxed = decode_timestamp(wire)
            .unwrap_or_else(|e| panic!("{}: payload {wire} must decode, got: {e}", name_of(vector)));
        let typed = TypedValue::try_from(boxed)
            .unwrap_or_else(|e| panic!("{}: payload {wire} must convert, got {e:?}", name_of(vector)));
        assert_eq!(
            typed,
            TypedValue::Timestamp(i64_field(vector, "millis")),
            "{}: payload {wire}",
            name_of(vector)
        );
    }
}

/// Each `wireRefused` vector is refused at decode, and the error text carries the
/// group's message.
#[test]
fn timestamp_unit_wire_refuses_fixture() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "wireRefused") {
        let wire = str_field(vector, "wire");
        let detail = str_field(vector, "detail");
        let err = decode_timestamp(wire)
            .expect_err(&format!("{}: payload {wire} must be refused at decode", name_of(vector)));
        assert!(
            err.to_string().contains(detail),
            "{}: payload {wire}: expected `{detail}`, got: {err}",
            name_of(vector)
        );
    }
}

/// Each `millisToSeconds` vector: the outbound conversion divides milliseconds by 1000,
/// truncating toward zero.
#[test]
fn timestamp_unit_millis_truncate_to_seconds() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "millisToSeconds") {
        let millis = i64_field(vector, "millis");
        let seconds = i64_field(vector, "seconds");
        match SyncValueBox::from(TypedValue::Timestamp(millis)) {
            SyncValueBox::Timestamp(got) => assert_eq!(got, seconds, "{}: {millis} ms", name_of(vector)),
            other => panic!("{}: expected a timestamp box, got {other:?}", name_of(vector)),
        }
    }
}

/// Each `programmaticBoxAccepted` vector: a boundary value built in code converts to
/// the milliseconds it names.
#[test]
fn timestamp_unit_programmatic_box_accepts_boundary() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "programmaticBoxAccepted") {
        let seconds = i64_field(vector, "seconds");
        let typed = TypedValue::try_from(SyncValueBox::Timestamp(seconds))
            .unwrap_or_else(|e| panic!("{}: {seconds} s must convert, got {e:?}", name_of(vector)));
        assert_eq!(typed, TypedValue::Timestamp(i64_field(vector, "millis")), "{}", name_of(vector));
    }
}

/// Each `programmaticBoxRefused` vector: seconds past the range are refused with a
/// DecodingFailure, when they sit directly in the box and when nested in arrays.
#[test]
fn timestamp_unit_programmatic_box_refuses_out_of_range() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "programmaticBoxRefused") {
        let seconds = i64_field(vector, "seconds");
        let name = name_of(vector);
        let shapes = [
            SyncValueBox::Timestamp(seconds),
            SyncValueBox::Array(vec![SyncValueBox::Timestamp(seconds)]),
            SyncValueBox::Array(vec![SyncValueBox::Array(vec![SyncValueBox::Timestamp(seconds)])]),
        ];
        for shape in shapes {
            let err = refusal_of(TypedValue::try_from(shape));
            assert_refused_out_of_range(&err, name);
        }
    }
}

/// Each `millisRoundTrip` vector: milliseconds go out as truncated seconds and come
/// back as whole seconds in milliseconds. The boundary vectors truncate just inside
/// the range edge, so they are accepted.
#[test]
fn timestamp_unit_round_trip_accepts_fixture() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "millisRoundTrip") {
        let name = name_of(vector);
        let boxed = SyncValueBox::from(TypedValue::Timestamp(i64_field(vector, "millis")));
        match &boxed {
            SyncValueBox::Timestamp(got) => {
                assert_eq!(*got, i64_field(vector, "seconds"), "{name}: outbound seconds")
            }
            other => panic!("{name}: expected a timestamp box, got {other:?}"),
        }
        let back = TypedValue::try_from(boxed)
            .unwrap_or_else(|e| panic!("{name}: inbound must convert, got {e:?}"));
        assert_eq!(back, TypedValue::Timestamp(i64_field(vector, "backMillis")), "{name}: inbound milliseconds");
    }
}

/// Each `millisRoundTripRefused` vector: milliseconds whose seconds fall outside the
/// range are refused when the box is converted back, so the value never reaches an
/// authoriser.
#[test]
fn timestamp_unit_round_trip_refuses_beyond_range() {
    let doc = unit_vectors();
    for vector in vectors(&doc, "millisRoundTripRefused") {
        let name = name_of(vector);
        let boxed = SyncValueBox::from(TypedValue::Timestamp(i64_field(vector, "millis")));
        let err = refusal_of(TypedValue::try_from(boxed));
        assert_refused_out_of_range(&err, name);
    }
}

/// Nested arrays convert element by element, to the depth the wire allows. One
/// out-of-range element refuses the whole array, even beside a valid sibling.
#[test]
fn timestamp_unit_nested_arrays_convert_and_refuse() {
    let valid = SyncValueBox::Array(vec![SyncValueBox::Array(vec![SyncValueBox::Array(vec![
        SyncValueBox::Timestamp(1_700_000_000),
    ])])]);
    let typed = TypedValue::try_from(valid)
        .unwrap_or_else(|e| panic!("nested valid timestamps must convert, got {e:?}"));
    assert_eq!(
        typed,
        TypedValue::Array(vec![TypedValue::Array(vec![TypedValue::Array(vec![
            TypedValue::Timestamp(1_700_000_000_000),
        ])])])
    );

    let mixed = SyncValueBox::Array(vec![
        SyncValueBox::Timestamp(1),
        SyncValueBox::Array(vec![SyncValueBox::Timestamp(-9_007_199_254_740_993)]),
    ]);
    let err = refusal_of(TypedValue::try_from(mixed));
    assert_refused_out_of_range(&err, "nested array with one out-of-range element");
}
