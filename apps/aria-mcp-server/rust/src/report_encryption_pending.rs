use genius_locus_kit::EstateOpenPosture;

/// Report a SQLite estate in GeniusLocusKit's encryption-pending posture:
/// a registered estate whose file is still plaintext while a key waits
/// for it. `main` calls it after `EstateOpenPosture::resolve_with_key_origin`, with a
/// sink that writes the line to stderr.
///
/// This function cannot fail. The posture is already decided when it runs:
/// GeniusLocusKit's `resolve_file_with_key_origin` sets `encryption_pending` from a
/// filesystem `lstat` (`symlink_metadata`) of the key file beside the database. There
/// is no Keychain probe in this port, so there is no probe-failure line. A key path
/// that cannot be inspected counts as occupied, so it reports pending rather than
/// failing. If the posture resolve fails as a whole, `main` prints
/// `aria-mcp: estate encryption posture unavailable: {error}` and exits 1 before
/// this function is reached.
///
/// Pending: one line, `ARIA_MCP warning: ` and then the library's
/// `encryption_pending_notice()` as GeniusLocusKit words it, byte-identical to
/// the Swift port's line. Not pending: nothing. The notice never refuses the
/// open; the estate opens plaintext either way.
pub(crate) fn report_encryption_pending(posture: &EstateOpenPosture, mut warn: impl FnMut(&str)) {
    if let Some(notice) = posture.encryption_pending_notice() {
        warn(&format!("ARIA_MCP warning: {notice}"));
    }
}

#[cfg(test)]
#[path = "report_encryption_pending/report_encryption_pending_tests.rs"]
mod encryption_pending_tests;
