use substrate_types::fingerprint256::Fingerprint256;

/// Unpack block 0 of a `Fingerprint256` back to an i64 bitmap
/// column. Inverse of [`fingerprint_from_column`](super::fingerprint_from_column). Blocks 1–3
/// are ignored.
///
/// Bit-equivalent to Swift's `Fingerprint256.int64Column`.
#[inline]
pub fn column_from_fingerprint(fp: &Fingerprint256) -> i64 {
    fp.block0 as i64
}
