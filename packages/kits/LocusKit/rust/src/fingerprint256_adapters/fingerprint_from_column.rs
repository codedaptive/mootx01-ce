use substrate_types::fingerprint256::Fingerprint256;

/// Pack a single i64 bitmap column into block 0 of a
/// `Fingerprint256` with blocks 1–3 zero. The packing is a
/// type-shape convention for routing per-column bit math through
/// substrate_types or substrate_kernel primitives at canonical width.
///
/// Bit-equivalent to Swift's `Fingerprint256(int64Column:)`.
#[inline]
pub fn fingerprint_from_column(value: i64) -> Fingerprint256 {
    Fingerprint256::new(value as u64, 0, 0, 0)
}
