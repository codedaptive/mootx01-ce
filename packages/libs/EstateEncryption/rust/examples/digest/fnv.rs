/// FNV-1a 64-bit offset basis (ESTATEENCRYPTION_SPEC § 10.1). Every accumulator
/// in this example starts here.
pub(crate) const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Folds `bytes` into the FNV-1a accumulator `acc`, one byte at a time. Not a
/// cryptographic digest: this compares two local files that are both already
/// trusted, and it needs no dependency.
pub(crate) fn fold(acc: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *acc ^= *b as u64;
        *acc = acc.wrapping_mul(0x100_0000_01b3);
    }
}
