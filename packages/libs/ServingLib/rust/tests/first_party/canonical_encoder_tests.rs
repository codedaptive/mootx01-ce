// codechi:test zit
use std::collections::BTreeMap;

use serving_lib::CanonicalEncoder;

use super::support::profile::mootx01_profile;
use super::support::{vector_descriptor, INSTANCE_UUID};

fn encoded(build: impl FnOnce(&mut CanonicalEncoder)) -> Vec<u8> {
    let mut encoder = CanonicalEncoder::new();
    build(&mut encoder);
    encoder.into_bytes()
}

fn map(entries: &[(&str, u64)]) -> BTreeMap<String, u64> {
    entries.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn canonical_field_shapes() {
    let rows: Vec<(&str, Vec<u8>, Vec<u8>)> = vec![
        ("string", encoded(|e| e.append_string("AB")), vec![0, 0, 0, 2, 0x41, 0x42]),
        ("u64", encoded(|e| e.append_u64(1)), vec![0, 0, 0, 0, 0, 0, 0, 1]),
        ("u32", encoded(|e| e.append_u32(0x0102_0304)), vec![1, 2, 3, 4]),
        ("u16 status", encoded(|e| e.append_u16(401)), vec![0x01, 0x91]),
        (
            "uuid",
            encoded(|e| e.append_uuid(INSTANCE_UUID)),
            vec![0x3F, 0x25, 0x04, 0xE0, 0x4F, 0x89, 0x11, 0xD3, 0x9A, 0x0C, 0x03, 0x05, 0xE8, 0x2C, 0x33, 0x01],
        ),
        ("bytes", encoded(|e| e.append_bytes(&[0xAA, 0xBB])), vec![0, 0, 0, 2, 0xAA, 0xBB]),
    ];
    for (name, actual, expected) in rows {
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn canonical_capabilities_are_order_independent() {
    let forward = encoded(|e| e.append_capabilities(&["tool-surface".into(), "authenticated-first-party".into()]));
    let reverse = encoded(|e| e.append_capabilities(&["authenticated-first-party".into(), "tool-surface".into()]));
    assert_eq!(forward, reverse);
    assert_eq!(forward[..4], [0, 0, 0, 2]);
    assert_eq!(forward[4..8], [0, 0, 0, 25]);
    assert_eq!(&forward[8..33], b"authenticated-first-party");
}

#[test]
fn canonical_encoding_is_unambiguous() {
    let first = encoded(|e| {
        e.append_string("a");
        e.append_string("bc");
    });
    let second = encoded(|e| {
        e.append_string("ab");
        e.append_string("c");
    });
    assert_ne!(first, second);
}

#[test]
fn valid_fields_encode_unchanged() {
    let input = vector_descriptor(vec![]).mac_input(&mootx01_profile());
    assert_eq!(input[25..33], [0, 0, 0, 0, 0, 0, 0, 2]);
}

#[test]
fn append_sorted_map_empty_map_bytes_and_value_sensitivity() {
    assert_eq!(encoded(|e| e.append_sorted_map(&map(&[]))), vec![0, 0, 0, 0]);
    let first = encoded(|e| e.append_sorted_map(&map(&[("a", 1)])));
    let changed = encoded(|e| e.append_sorted_map(&map(&[("a", 2)])));
    assert_ne!(first, changed);
    assert_eq!(first[..first.len() - 8], changed[..changed.len() - 8]);
    assert_eq!(first[first.len() - 8..], [0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(changed[changed.len() - 8..], [0, 0, 0, 0, 0, 0, 0, 2]);
}

#[test]
fn append_sorted_map_golden_bytes() {
    assert_eq!(
        encoded(|e| e.append_sorted_map(&map(&[("a", 1)]))),
        vec![0, 0, 0, 1, 0, 0, 0, 1, 0x61, 0, 0, 0, 0, 0, 0, 0, 1]
    );
}

#[test]
fn append_sorted_map_uses_lexicographic_order() {
    let bytes = encoded(|e| e.append_sorted_map(&map(&[("z", 2), ("a", 1)])));
    assert_eq!(
        bytes,
        vec![
            0, 0, 0, 2, 0, 0, 0, 1, 0x61, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0x7A, 0, 0, 0, 0, 0,
            0, 0, 2,
        ]
    );
}
