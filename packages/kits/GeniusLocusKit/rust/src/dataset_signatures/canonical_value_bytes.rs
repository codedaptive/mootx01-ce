// dataset_signatures/canonical_value_bytes.rs — the canonical byte encoding of a
// typed value, with its HLC and fingerprint packers.

use persistence_kit::types::TypedValue;
use substrate_types::{Fingerprint256, HLC};

use super::byte_helpers::{append_i64_be, append_u32_be, append_u64_be};

/// Encode a `TypedValue` to its canonical byte representation.
///
/// The encoding is a type tag followed by a value-specific payload.
/// Big-endian integers throughout.
///
/// Tag assignments are fixed: changing one changes the signature bytes.
///   `0x00`  Null
///   `0x01`  Bool   — 1 payload byte (0x01 = true, 0x00 = false)
///   `0x02`  Int    — 8 bytes i64 BE
///   `0x03`  Bitmap — 8 bytes i64 BE (same wire as Int; tag is distinct)
///   `0x04`  Float  — 8 bytes u64 BE (f64.to_bits() big-endian)
///   `0x05`  Text   — u32 BE length + UTF-8 bytes
///   `0x06`  Blob   — u32 BE length + raw bytes
///   `0x07`  Uuid   — 16 bytes in RFC 4122 byte order
///   `0x08`  Timestamp — 8 bytes i64 BE (the stored i64 value directly)
///   `0x09`  Json   — u32 BE length + raw bytes
///   `0x0A`  Hlc    — 8 bytes u64 BE (HLC packed value)
///   `0x0B`  Fingerprint — 32 bytes
///   `0x0C`  Array  — u32 BE element count + recursive encoding
pub fn canonical_value_bytes(value: &TypedValue) -> Vec<u8> {
    let mut out = Vec::new();
    match value {
        TypedValue::Null => {
            out.push(0x00);
        }
        TypedValue::Bool(b) => {
            out.push(0x01);
            out.push(if *b { 0x01 } else { 0x00 });
        }
        TypedValue::Int(i) => {
            out.push(0x02);
            append_i64_be(&mut out, *i);
        }
        TypedValue::Bitmap(i) => {
            // Same wire as Int but distinct tag (0x03 vs 0x02) so
            // Int(7) ≠ Bitmap(7) in the fingerprint.
            out.push(0x03);
            append_i64_be(&mut out, *i);
        }
        TypedValue::Float(f) => {
            // f64 bit-pattern as u64 BE. NaN bit-patterns are preserved exactly.
            out.push(0x04);
            append_u64_be(&mut out, f.to_bits());
        }
        TypedValue::Text(s) => {
            out.push(0x05);
            let bytes = s.as_bytes();
            append_u32_be(&mut out, bytes.len() as u32);
            out.extend_from_slice(bytes);
        }
        TypedValue::Blob(b) => {
            out.push(0x06);
            append_u32_be(&mut out, b.len() as u32);
            out.extend_from_slice(b);
        }
        TypedValue::Uuid(u) => {
            // `uuid::Uuid::as_bytes()` returns the 16 bytes in RFC 4122 field order.
            out.push(0x07);
            out.extend_from_slice(u.as_bytes());
        }
        TypedValue::Timestamp(i) => {
            // The stored i64 (seconds since epoch in the persistence layer) is written as-is.
            out.push(0x08);
            append_i64_be(&mut out, *i);
        }
        TypedValue::Json(b) => {
            out.push(0x09);
            append_u32_be(&mut out, b.len() as u32);
            out.extend_from_slice(b);
        }
        TypedValue::Hlc(h) => {
            // HLC packed as u64 BE.
            out.push(0x0A);
            append_u64_be(&mut out, hlc_packed(h));
        }
        TypedValue::Fingerprint(f) => {
            out.push(0x0B);
            out.extend_from_slice(&fingerprint_bytes(f));
        }
        TypedValue::Array(elements) => {
            out.push(0x0C);
            append_u32_be(&mut out, elements.len() as u32);
            for elem in elements {
                out.extend_from_slice(&canonical_value_bytes(elem));
            }
        }
    }
    out
}

/// Extract the packed u64 from an HLC value.
///
/// HLC wire format: physical time in the lower 40 bits, logical count in
/// bits 40–55, node ID in bits 56–63.
fn hlc_packed(h: &HLC) -> u64 {
    // The HLC struct fields: physicalTime (i64), logicalCount (i32), nodeID (i32).
    // Packed form: node (8 bits, truncated) | logical (16 bits, truncated) | phys (40 bits).
    let node = (h.node_id as u64 & 0xFF) << 56;
    let logical = ((h.logical_count as u64) & 0xFFFF) << 40;
    let phys = (h.physical_time as u64) & 0xFF_FFFF_FFFF;
    node | logical | phys
}

/// Extract the 32-byte wire representation from a Fingerprint256.
fn fingerprint_bytes(f: &Fingerprint256) -> [u8; 32] {
    f.wire_bytes()
}
