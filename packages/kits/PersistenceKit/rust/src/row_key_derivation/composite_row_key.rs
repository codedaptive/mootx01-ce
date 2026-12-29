// composite_row_key.rs
//
// Content-derived `RowKey` for a composite primary key (encoding v1). The Swift
// port produces identical bytes; `tests::composite_row_key_shared_vectors` in
// `row_key_derivation/tests.rs` holds the cross-port vectors.
//
// Each field carries a type tag and a length, so ("a:b", "c") and ("a", "b:c"),
// or Int 1 and Text "1", encode differently: no joined-text collisions.

use std::collections::BTreeMap;
use uuid::Uuid;
use crate::TypedValue;

/// Domain prefix: keeps these keys apart from any other SHA-256 derived UUID.
const DOMAIN: &[u8] = b"PersistenceKit.compositeRowKey.v1\0";

/// Derive the `RowKey` of a composite-primary-key row from its key columns.
///
/// The key is SHA-256 over `DOMAIN` followed by one tagged, length-prefixed
/// field per column of `primary_key`, in declared order; a column absent from
/// `values` encodes as Null. The first 16 bytes become a version-5, RFC 4122
/// variant UUID, the same bit placement as `deterministic_row_key`. Equal key
/// values give the same key on every store and in both ports.
pub fn composite_row_key(primary_key: &[String], values: &BTreeMap<String, TypedValue>) -> Uuid {
    let mut input = DOMAIN.to_vec();
    for column in primary_key {
        encode_field(&mut input, values.get(column).unwrap_or(&TypedValue::Null));
    }
    super::uuid_from_digest(&super::sha256::hash(&input))
}

/// Append `tag || payload length (u64 BE) || payload` for one value.
fn encode_field(out: &mut Vec<u8>, value: &TypedValue) {
    let (tag, payload): (u8, Vec<u8>) = match value {
        TypedValue::Null => (0x00, Vec::new()),
        TypedValue::Bool(b) => (0x01, vec![u8::from(*b)]),
        TypedValue::Int(i) => (0x02, i.to_be_bytes().to_vec()),
        TypedValue::Bitmap(i) => (0x03, i.to_be_bytes().to_vec()),
        TypedValue::Float(f) => (0x04, canonical_float_bits(*f).to_be_bytes().to_vec()),
        TypedValue::Text(s) => (0x05, s.as_bytes().to_vec()),
        TypedValue::Blob(bytes) => (0x06, bytes.clone()),
        TypedValue::Uuid(u) => (0x07, u.as_bytes().to_vec()),
        // The millisecond value storage writes, so a clamped write and its
        // read-back derive one key.
        TypedValue::Timestamp(ms) => {
            (0x08, crate::timestamp::clamp_round_trip_ms(*ms).to_be_bytes().to_vec())
        }
        TypedValue::Json(bytes) => (0x09, bytes.clone()),
        // From the public fields: `HLC::packed` is lossy.
        TypedValue::Hlc(hlc) => (
            0x0A,
            [
                &hlc.physical_time.to_be_bytes()[..],
                &hlc.logical_count.to_be_bytes(),
                &hlc.node_id.to_be_bytes(),
            ]
            .concat(),
        ),
        TypedValue::Fingerprint(fp) => (
            0x0B,
            [fp.block0, fp.block1, fp.block2, fp.block3]
                .iter()
                .flat_map(|block| block.to_be_bytes())
                .collect(),
        ),
        TypedValue::Array(elements) => {
            let mut payload = Vec::new();
            for element in elements {
                encode_field(&mut payload, element);
            }
            (0x0C, payload)
        }
    };
    out.push(tag);
    out.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    out.extend_from_slice(&payload);
}

/// Float bits with -0.0 written as +0.0 and every NaN as the one quiet NaN,
/// so values that compare equal (or are all NaN) derive one key.
fn canonical_float_bits(f: f64) -> u64 {
    if f.is_nan() {
        0x7FF8_0000_0000_0000
    } else if f == 0.0 {
        0
    } else {
        f.to_bits()
    }
}
