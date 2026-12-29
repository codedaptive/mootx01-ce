//! commands/dream/tests/support.rs — shared helper for the dream command's tests: the session id
//! contract-form check.

/// Checks one id byte by byte against the contract form
/// `^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$` (a byte
/// check, not a regex match): 36 bytes, hyphens at 8, 13, 18 and 23,
/// lowercase hex everywhere else.
pub(super) fn assert_contract_form(label: &str, id: &str) {
    assert_eq!(id.len(), 36, "{label} session id must be 36 chars (8-4-4-4-12), got {id:?}");
    for (i, b) in id.bytes().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            assert_eq!(b, b'-', "{label} session id position {i} must be '-', got {id:?}");
        } else {
            assert!(
                matches!(b, b'0'..=b'9' | b'a'..=b'f'),
                "{label} session id position {i} must be [0-9a-f], got {:?} in {id:?}",
                b as char
            );
        }
    }
}
