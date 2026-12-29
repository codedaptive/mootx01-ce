//! `REVIEW_NAMESPACE`: the fixed namespace `derive_id` and
//! `derive_id_from_joined` hash before their components.

/// Fixed review-family ID derivation namespace. MUST NOT change: changing it
/// breaks Swift/Rust parity.
///
/// Bytes: 4c 6f 72 57 52 65 76 69 65 77 00 00 00 00 00 01
/// ("LocuRevi" + "ew" + zeros).
pub(super) const REVIEW_NAMESPACE: &[u8] = &[
    0x4c, 0x6f, 0x72, 0x57, 0x52, 0x65, 0x76, 0x69,
    0x65, 0x77, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
];
