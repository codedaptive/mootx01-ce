use super::*;

/// Stable identifier for a held table/row/HLC version, byte-identical to Swift.
pub(super) fn fed_skew_entry_id(record: &SyncRecord) -> Uuid {
    // FNV-1a-128 over UTF-8(table), a zero delimiter, RFC 4122 row-key bytes,
    // and the full-width little-endian HLC wire bytes. Wrapping is part of FNV.
    const OFFSET: u128 = 0x6c62272e07bb014262b821756295c58d;
    const PRIME: u128 = 0x0000000001000000000000000000013B;
    let hlc_wire = HLC::from(record.hlc).wire_bytes();
    let mut hash = OFFSET;
    for byte in record.table.as_bytes().iter().copied()
        .chain(std::iter::once(0))
        .chain(record.row_key.as_bytes().iter().copied())
        .chain(hlc_wire)
    {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    // The hash is big-endian in the UUID, with custom version 8 and RFC variant.
    let mut bytes = hash.to_be_bytes();
    bytes[6] = (bytes[6] & 0x0F) | 0x80;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    Uuid::from_bytes(bytes)
}
