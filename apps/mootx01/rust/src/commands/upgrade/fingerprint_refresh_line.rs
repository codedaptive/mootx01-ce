/// The fingerprint refresh's transcript line for `rewritten` drawers: a count
/// only, never content.
pub(super) fn fingerprint_refresh_line(rewritten: usize) -> String {
    if rewritten == 0 {
        "  ✓ drawer fingerprints: every stored fingerprint is the one its row hashes to".to_string()
    } else {
        format!("  ✓ drawer fingerprints: {rewritten} rewritten to the one the row hashes to")
    }
}
