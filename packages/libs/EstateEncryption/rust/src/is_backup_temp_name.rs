//! Whether a name is a staging temp of a backup record.

/// Whether `name` is a staging temp of `record_name`: exactly `.`, the record
/// name, `.`, 16 lowercase hex digits and `.tmp`, 38 bytes in all for a record
/// name of 16 characters. The match is byte for byte and case-sensitive, so an
/// uppercase or short or non-hex suffix, a missing leading dot, or another
/// suffix is not a temp. The length is checked before any byte is indexed.
pub(crate) fn is_backup_temp_name(name: &[u8], record_name: &str) -> bool {
    let record = record_name.as_bytes();
    let prefix_len = 1 + record.len() + 1;
    name.len() == prefix_len + 16 + 4
        && name[0] == b'.'
        && name[1..1 + record.len()] == *record
        && name[1 + record.len()] == b'.'
        && name[prefix_len..prefix_len + 16].iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && name.ends_with(b".tmp")
}
