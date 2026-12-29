// codechi:test zit
use super::*;
use std::collections::HashMap;

#[test]
fn u32_round_trips_little_endian() {
    let mut w = BasisWriter::new();
    w.write_u32(0x0102_0304);
    let bytes = w.into_bytes();
    // Little-endian: low byte first.
    assert_eq!(bytes, vec![0x04, 0x03, 0x02, 0x01]);
    let mut r = BasisReader::new(&bytes);
    assert_eq!(r.read_u32().unwrap(), 0x0102_0304);
}

#[test]
fn f32_round_trips_via_bit_pattern() {
    let mut w = BasisWriter::new();
    // -0.0 and a subnormal must survive the bit-pattern round trip.
    w.write_f32(-0.0);
    w.write_f32(f32::from_bits(0x0000_0001));
    let bytes = w.into_bytes();
    let mut r = BasisReader::new(&bytes);
    assert_eq!(r.read_f32().unwrap().to_bits(), (-0.0f32).to_bits());
    assert_eq!(r.read_f32().unwrap().to_bits(), 0x0000_0001);
}

#[test]
fn string_map_is_sorted_by_utf8_bytes() {
    let mut map = HashMap::new();
    map.insert("car".to_string(), vec![1.0f32]);
    map.insert("apple".to_string(), vec![2.0f32]);
    map.insert("banana".to_string(), vec![3.0f32]);
    let mut w = BasisWriter::new();
    w.write_string_f32_vector_map(&map);
    let bytes = w.into_bytes();
    let mut r = BasisReader::new(&bytes);
    // The reader returns a map, but we verify ordering by re-reading the
    // raw stream: the first key after the u32 count must be "apple".
    assert_eq!(r.read_u32().unwrap(), 3); // entry count
    assert_eq!(r.read_string().unwrap(), "apple");
}

#[test]
fn truncated_blob_errors_not_panics() {
    let bytes = vec![0x01, 0x02]; // too short for a u32
    let mut r = BasisReader::new(&bytes);
    let err = r.read_u32().unwrap_err();
    assert!(matches!(err, BasisCodecError::Truncated(_)));
}

#[test]
fn unknown_version_is_rejected() {
    let bytes = vec![0xFF]; // version 255
    let mut r = BasisReader::new(&bytes);
    let err = r.expect_version(BASIS_FORMAT_VERSION).unwrap_err();
    assert!(matches!(err, BasisCodecError::UnsupportedVersion(_)));
}

#[test]
fn magic_mismatch_is_rejected() {
    let bytes = vec![b'X', b'X', b'X', b'X'];
    let mut r = BasisReader::new(&bytes);
    let err = r.expect_magic(b"RIB1").unwrap_err();
    assert!(matches!(err, BasisCodecError::MagicMismatch(_)));
}
