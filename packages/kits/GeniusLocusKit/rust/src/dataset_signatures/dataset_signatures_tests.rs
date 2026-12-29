// codechi:test rit
// dataset_signatures/dataset_signatures_tests.rs — anchor preimages, cross-leg
// hashes, canonical value bytes, top-K and schema sensitivity.
// Over 150 lines: the tests of the dataset signatures' preimages, hashes, canonical value bytes and schema sensitivity; the conversion splits a test file only past 300 lines.

use super::*;
use persistence_kit::dataset_store::ColumnStats;
use persistence_kit::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;
use locus_kit::dataset_handle::DatasetColumnSummary;
use substrate_kernel::sha256::hash as sha256_hash;

// MARK: - Cross-leg anchor hex constants (test-only)
//
// These hex strings are the expected SHA-256 output for the fixed anchor
// fixture (one column "n" INTEGER, zero rows, all-zero stats).
//
// Locked: changing these changes the preimage format; record that in the commit message.

/// SHA-256 of the 25-byte table anchor preimage (traced in
/// `anchor_table_preimage_bytes`).
const ANCHOR_TABLE_SIG_HEX: &str =
    "29078b656d47f2be5f6b30917265db16116fac4f2f207049a92e1d48cf5b832b";

/// SHA-256 of the 47-byte column anchor preimage (traced in
/// `anchor_column_preimage_bytes`).
const ANCHOR_COLUMN_SIG_HEX: &str =
    "8280ce98f78f9324c28c38412f0de3bd14cdf9669c2aec80871919574bccfb05";

// MARK: - Anchor preimage tests

/// Verify the table signature preimage byte layout for the anchor.
///
/// Fixture: columns=[{name:"n", dataType:"INTEGER"}], sampled_rows=[].
#[test]
fn anchor_table_preimage_bytes() {
    let cols = vec![DatasetColumnSummary {
        name: "n".to_string(),
        data_type: "INTEGER".to_string(),
    }];
    let preimage = table_signature_preimage(&cols, &[]);
    let expected: Vec<u8> = vec![
        0x10,                                          // domain tag
        0x00, 0x00, 0x00, 0x01,                        // column count = 1
        0x00, 0x00, 0x00, 0x01,                        // "n" length = 1
        0x6E,                                          // 'n'
        0x00, 0x00, 0x00, 0x07,                        // "INTEGER" length = 7
        0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,     // "INTEGER"
        0x00, 0x00, 0x00, 0x00,                        // sample_row_count = 0
    ];
    assert_eq!(preimage, expected, "table anchor preimage must match documented layout");
}

/// Verify the column signature preimage byte layout for the anchor.
///
/// Fixture: name="n", dataType="INTEGER", stats=all-zero, top_k=[].
#[test]
fn anchor_column_preimage_bytes() {
    let stats = ColumnStats {
        count: 0,
        distinct_count: 0,
        null_count: 0,
        min: TypedValue::Null,
        max: TypedValue::Null,
    };
    let preimage = column_signature_preimage("n", "INTEGER", &stats, &[]);
    let expected: Vec<u8> = vec![
        0x11,                                              // domain tag
        0x00, 0x00, 0x00, 0x01,                            // "n" length = 1
        0x6E,                                              // 'n'
        0x00, 0x00, 0x00, 0x07,                            // "INTEGER" length = 7
        0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,         // "INTEGER"
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // count = 0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // distinct_count = 0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,   // null_count = 0
        0x00,                                              // min = null
        0x00,                                              // max = null
        0x00, 0x00, 0x00, 0x00,                            // top_k_actual = 0
    ];
    assert_eq!(preimage, expected, "column anchor preimage must match documented layout");
}

// MARK: - Cross-leg anchor: SHA-256 of fixed preimage

/// Assert the SHA-256 of the table anchor preimage equals the hardcoded
/// expected hex.
///
/// If this test fails after a preimage change, the vector moves with the preimage
/// and the commit message must document the change.
#[test]
fn cross_leg_anchor_table_hash() {
    // 25-byte anchor preimage (see anchor_table_preimage_bytes for the layout).
    let preimage: Vec<u8> = vec![
        0x10,
        0x00, 0x00, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x01,
        0x6E,
        0x00, 0x00, 0x00, 0x07,
        0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,
        0x00, 0x00, 0x00, 0x00,
    ];
    let digest = sha256_hash(&preimage);
    let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(hex, ANCHOR_TABLE_SIG_HEX,
        "SHA-256 of table anchor preimage must equal the locked cross-leg hex");
}

/// Assert the SHA-256 of the column anchor preimage equals the hardcoded
/// expected hex.
#[test]
fn cross_leg_anchor_column_hash() {
    // 47-byte anchor preimage (see anchor_column_preimage_bytes for the layout).
    let preimage: Vec<u8> = vec![
        0x11,
        0x00, 0x00, 0x00, 0x01,
        0x6E,
        0x00, 0x00, 0x00, 0x07,
        0x49, 0x4E, 0x54, 0x45, 0x47, 0x45, 0x52,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
        0x00,
        0x00, 0x00, 0x00, 0x00,
    ];
    let digest = sha256_hash(&preimage);
    let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(hex, ANCHOR_COLUMN_SIG_HEX,
        "SHA-256 of column anchor preimage must equal the locked cross-leg hex");
}

// MARK: - Canonical value bytes spot-checks

#[test]
fn canonical_null_is_single_zero() {
    assert_eq!(canonical_value_bytes(&TypedValue::Null), vec![0x00]);
}

#[test]
fn canonical_bool_tags_and_values() {
    assert_eq!(canonical_value_bytes(&TypedValue::Bool(true)),  vec![0x01, 0x01]);
    assert_eq!(canonical_value_bytes(&TypedValue::Bool(false)), vec![0x01, 0x00]);
}

#[test]
fn canonical_int_one_is_nine_bytes() {
    let bytes = canonical_value_bytes(&TypedValue::Int(1));
    assert_eq!(bytes.len(), 9, "tag(1) + i64(8) = 9 bytes");
    assert_eq!(bytes[0], 0x02, "int tag must be 0x02");
    assert_eq!(bytes[8], 0x01, "last byte of i64(1) BE must be 0x01");
    assert!(bytes[1..8].iter().all(|&b| b == 0x00),
        "upper 7 bytes of i64(1) must be 0x00");
}

#[test]
fn canonical_int_and_bitmap_use_distinct_tags() {
    let int_bytes    = canonical_value_bytes(&TypedValue::Int(7));
    let bitmap_bytes = canonical_value_bytes(&TypedValue::Bitmap(7));
    assert_eq!(int_bytes[0],    0x02, "int tag must be 0x02");
    assert_eq!(bitmap_bytes[0], 0x03, "bitmap tag must be 0x03");
    assert_ne!(int_bytes, bitmap_bytes, "Int(7) and Bitmap(7) must differ");
}

#[test]
fn canonical_float_one_uses_f64_bit_pattern() {
    // 1.0 f64 bit-pattern = 0x3FF0000000000000
    let bytes = canonical_value_bytes(&TypedValue::Float(1.0));
    assert_eq!(bytes.len(), 9, "tag(1) + u64(8) = 9 bytes");
    assert_eq!(bytes[0], 0x04, "float tag must be 0x04");
    assert_eq!(bytes[1], 0x3F, "first byte of f64(1.0) bit-pattern BE must be 0x3F");
    assert_eq!(bytes[2], 0xF0, "second byte must be 0xF0");
}

#[test]
fn canonical_text_hi_exact_bytes() {
    // "hi" UTF-8 = [0x68, 0x69]
    let bytes = canonical_value_bytes(&TypedValue::Text("hi".to_string()));
    assert_eq!(bytes, vec![0x05, 0x00, 0x00, 0x00, 0x02, 0x68, 0x69]);
}

// MARK: - Top-K computation

#[test]
fn top_k_capped_at_k() {
    let rows: Vec<StorageRow> = (0i64..30)
        .map(|i| {
            let mut v = BTreeMap::new();
            v.insert("v".to_string(), TypedValue::Int(i));
            StorageRow { values: v }
        })
        .collect();
    let top_k = compute_top_k("v", &rows, 5);
    assert!(top_k.len() <= 5, "top-K must not exceed k=5");
}

#[test]
fn top_k_most_frequent_ranks_first() {
    // Three rows with value 42, one row with value 99.
    let make_row = |v: i64| {
        let mut vals = BTreeMap::new();
        vals.insert("x".to_string(), TypedValue::Int(v));
        StorageRow { values: vals }
    };
    let rows = vec![make_row(42), make_row(42), make_row(42), make_row(99)];
    let top_k = compute_top_k("x", &rows, 10);
    assert_eq!(top_k.len(), 2, "expected exactly 2 distinct values");
    match &top_k[0].0 {
        TypedValue::Int(v) => assert_eq!(*v, 42, "most frequent must rank first"),
        _ => panic!("expected Int(42) as first top-K entry"),
    }
}

#[test]
fn top_k_missing_key_is_skipped() {
    let mut v1 = BTreeMap::new();
    v1.insert("other".to_string(), TypedValue::Text("x".to_string()));
    let mut v2 = BTreeMap::new();
    v2.insert("target".to_string(), TypedValue::Int(1));
    let rows = vec![
        StorageRow { values: v1 },
        StorageRow { values: v2 },
    ];
    let top_k = compute_top_k("target", &rows, 10);
    assert_eq!(top_k.len(), 1, "row without the target key must be skipped");
}

// MARK: - Schema content affects the signature

#[test]
fn different_column_names_produce_different_preimages() {
    let p1 = table_signature_preimage(
        &[DatasetColumnSummary { name: "a".to_string(), data_type: "INTEGER".to_string() }],
        &[],
    );
    let p2 = table_signature_preimage(
        &[DatasetColumnSummary { name: "b".to_string(), data_type: "INTEGER".to_string() }],
        &[],
    );
    assert_ne!(p1, p2, "different column names must produce different preimages");
}

#[test]
fn different_declared_types_produce_different_column_preimages() {
    let stats = ColumnStats { count: 0, distinct_count: 0, null_count: 0,
                              min: TypedValue::Null, max: TypedValue::Null };
    let p1 = column_signature_preimage("x", "INTEGER", &stats, &[]);
    let p2 = column_signature_preimage("x", "TEXT", &stats, &[]);
    assert_ne!(p1, p2, "different declared types must produce different preimages");
}
