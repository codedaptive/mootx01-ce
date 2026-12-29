// row_attribute_view/uuid_string.rs
//
// `uuid_string`: the hyphenated UUID form `from` sorts row ids by.


// ---------------------------------------------------------------------------
// Implementation helpers
// ---------------------------------------------------------------------------

/// Format a u128 as a hyphenated UUID string ("xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx")
/// for sort ordering.
pub(super) fn uuid_string(v: u128) -> String {
    let b = v.to_be_bytes();
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3],
        b[4], b[5],
        b[6], b[7],
        b[8], b[9],
        b[10], b[11], b[12], b[13], b[14], b[15]
    )
}
