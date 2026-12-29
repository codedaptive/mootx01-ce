// codechi:test zit
// codec_tests.rs: the binding and snapshot codecs: wire vectors, raw UTF-8 identity and malformed frames.

use crate::engine::ingest_accounting_schema::{
    decode_bindings, decode_snapshot, encode_bindings, encode_snapshot, read_snapshot,
};
use super::accounting_values::{binding, snapshot, token};
use super::checkpoint_rows::{estate_values, model_values, put_checkpoint};
use super::expectations::expect_decoding;
use super::storage_fixtures::{full_storage, in_transaction};
use super::test_constants::MODEL_VERSION;

#[test]
fn binding_and_snapshot_wire_vectors() {
    let empty = hex("43494d560100000000");
    assert_eq!(encode_bindings(&[]), Ok(empty.clone()), "empty bindings");
    assert_eq!(decode_bindings(&empty), Ok(Vec::new()));

    let one = vec![binding("v1", &[1, 2])];
    let one_wire = hex("43494d560101000000020000007631020000000102");
    assert_eq!(encode_bindings(&one), Ok(one_wire.clone()), "one binding, codec [1,2]");
    assert_eq!(decode_bindings(&one_wire), Ok(one.clone()));

    let estate_only = snapshot(Vec::new());
    let estate_wire = hex("43494154010100000000000000020000000000000000000000");
    assert_eq!(
        encode_snapshot(&estate_only),
        Ok(estate_wire.clone()),
        "estate 1 rev 2, empty"
    );
    assert_eq!(decode_snapshot(&estate_wire), Ok(estate_only));

    let with_resource = snapshot(vec![token("m", 3, 4, one.clone())]);
    let resource_wire = hex(
        "43494154010100000000000000020000000000000001000000010000006d030000000000000004000000000000001500000043494d560101000000020000007631020000000102",
    );
    assert_eq!(
        encode_snapshot(&with_resource),
        Ok(resource_wire.clone()),
        "estate 1 rev 2, resource m epoch 3 rev 4 with the binding above"
    );
    assert_eq!(decode_snapshot(&resource_wire), Ok(with_resource));
}

#[test]
fn raw_utf8_identity() {
    let composed = "\u{e9}";
    let decomposed = "e\u{301}";
    assert_ne!(composed, decomposed, "composed and decomposed are distinct identities");
    assert_eq!(composed.as_bytes(), &[0xC3u8, 0xA9][..]);
    assert_eq!(decomposed.as_bytes(), &[0x65u8, 0xCC, 0x81][..]);

    // Raw byte order: the decomposed form (0x65) sorts before the composed form (0xC3).
    let both = vec![binding(decomposed, &[1]), binding(composed, &[1])];
    let wire = hex(&[
        "43494d560102000000",
        "03000000",
        "65cc81",
        "01000000",
        "01",
        "02000000",
        "c3a9",
        "01000000",
        "01",
    ]
    .concat());
    assert_eq!(
        encode_bindings(&both),
        Ok(wire.clone()),
        "raw-byte order, no normalization"
    );
    assert_eq!(decode_bindings(&wire), Ok(both));

    // Composed before decomposed is out of raw byte order, even though it is canonically equal.
    let out_of_order = hex(&[
        "43494d560102000000",
        "02000000",
        "c3a9",
        "01000000",
        "01",
        "03000000",
        "65cc81",
        "01000000",
        "01",
    ]
    .concat());
    expect_decoding(decode_bindings(&out_of_order), "composed before decomposed is unsorted");

    // Storage identity: the two spellings are two checkpoint rows and two resources.
    let storage = full_storage();
    put_checkpoint(&storage, estate_values("ready", 1, 1, 1));
    put_checkpoint(
        &storage,
        model_values(composed, "durable", 0, 2, 1, &[binding(MODEL_VERSION, &[1])]),
    );
    put_checkpoint(
        &storage,
        model_values(decomposed, "durable", 0, 3, 1, &[binding(MODEL_VERSION, &[1])]),
    );
    let resource_ids: Vec<String> = in_transaction(&storage, read_snapshot)
        .expect("snapshot with both spellings")
        .resources
        .into_iter()
        .map(|r| r.model_id)
        .collect();
    assert_eq!(
        resource_ids,
        vec![decomposed.to_string(), composed.to_string()],
        "resources ordered by raw bytes"
    );
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex digits"))
        .collect()
}

fn cimv(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = b"CIMV".to_vec();
    out.push(1);
    out.extend((entries.len() as u32).to_le_bytes());
    for (version, codec) in entries {
        out.extend((version.len() as u32).to_le_bytes());
        out.extend(version.as_bytes());
        out.extend((codec.len() as u32).to_le_bytes());
        out.extend(*codec);
    }
    out
}

fn ciat(estate: (i64, i64), resources: &[(&str, i64, i64, Vec<u8>)]) -> Vec<u8> {
    let mut out = b"CIAT".to_vec();
    out.push(1);
    out.extend(estate.0.to_le_bytes());
    out.extend(estate.1.to_le_bytes());
    out.extend((resources.len() as u32).to_le_bytes());
    for (id, epoch, revision, bindings) in resources {
        out.extend((id.len() as u32).to_le_bytes());
        out.extend(id.as_bytes());
        out.extend(epoch.to_le_bytes());
        out.extend(revision.to_le_bytes());
        out.extend((bindings.len() as u32).to_le_bytes());
        out.extend(bindings);
    }
    out
}

#[test]
fn malformed_frames_rejected() {
    let valid_bindings = cimv(&[("v1", &[1, 2])]);
    let mut bad_magic = valid_bindings.clone();
    bad_magic[0] = b'X';
    let mut bad_version = valid_bindings.clone();
    bad_version[4] = 2;
    let mut trailing = valid_bindings.clone();
    trailing.push(0);
    let truncated = valid_bindings[..valid_bindings.len() - 1].to_vec();
    let binding_cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty input", Vec::new()),
        ("bad magic", bad_magic),
        ("unsupported version", bad_version),
        ("truncated", truncated),
        ("trailing byte", trailing),
        (
            "count of two with one entry",
            hex(&["43494d5601", "02000000", "03000000", "65cc81", "01000000", "01"].concat()),
        ),
        ("count u32::MAX with no body", hex("43494d5601ffffffff")),
        ("length beyond the remaining bytes", hex("43494d560101000000ffffff7f61")),
        (
            "invalid UTF-8 model version",
            hex(&["43494d560101000000", "01000000", "ff", "01000000", "01"].concat()),
        ),
        ("unsorted entries", cimv(&[("v2", &[1]), ("v1", &[1])])),
        ("duplicate entries", cimv(&[("v1", &[1]), ("v1", &[2])])),
    ];
    for (why, bytes) in &binding_cases {
        expect_decoding(decode_bindings(bytes), why);
    }

    let valid_snapshot = ciat((1, 2), &[("m", 3, 4, cimv(&[("v1", &[1, 2])]))]);
    let mut snapshot_bad_magic = valid_snapshot.clone();
    snapshot_bad_magic[0] = b'X';
    let mut snapshot_bad_version = valid_snapshot.clone();
    snapshot_bad_version[4] = 2;
    let mut snapshot_trailing = valid_snapshot.clone();
    snapshot_trailing.push(0);
    let snapshot_truncated = valid_snapshot[..valid_snapshot.len() - 1].to_vec();
    let mut nested_version = cimv(&[]);
    nested_version[4] = 2;
    let mut nested_trailing = cimv(&[("v1", &[1])]);
    nested_trailing.push(0);
    let snapshot_cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty input", Vec::new()),
        ("bad magic", snapshot_bad_magic),
        ("unsupported version", snapshot_bad_version),
        ("truncated", snapshot_truncated),
        ("trailing byte", snapshot_trailing),
        (
            "resource count u32::MAX with no body",
            hex("43494154010100000000000000020000000000000000ffffffff"),
        ),
        (
            "unsorted resources",
            ciat((1, 2), &[("b", 1, 1, cimv(&[])), ("a", 1, 1, cimv(&[]))]),
        ),
        (
            "duplicate resources",
            ciat((1, 2), &[("a", 1, 1, cimv(&[])), ("a", 1, 1, cimv(&[]))]),
        ),
        ("resource epoch zero", ciat((1, 2), &[("m", 0, 1, cimv(&[]))])),
        ("resource revision negative", ciat((1, 2), &[("m", 1, -1, cimv(&[]))])),
        ("estate epoch negative", ciat((-1, 2), &[])),
        ("estate revision negative", ciat((1, -1), &[])),
        (
            "invalid UTF-8 model id",
            hex(&[
                "43494154",
                "01",
                "0100000000000000",
                "0200000000000000",
                "01000000",
                "01000000",
                "ff",
                "0300000000000000",
                "0400000000000000",
                "00000000",
            ]
            .concat()),
        ),
        (
            "nested bindings with an unsupported version",
            ciat((1, 2), &[("m", 3, 4, nested_version)]),
        ),
        (
            "nested bindings with a trailing byte",
            ciat((1, 2), &[("m", 3, 4, nested_trailing)]),
        ),
    ];
    for (why, bytes) in &snapshot_cases {
        expect_decoding(decode_snapshot(bytes), why);
    }
}
