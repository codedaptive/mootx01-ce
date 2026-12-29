//! commands/pending_notice_line.rs — `pending_notice_line`, the stderr line a command prints when its estate open is pending encryption.

/// The stderr line a command prints when its estate open is pending encryption:
/// the GeniusLocusKit notice under the command's name, as
/// `mootx01 drain: encryption pending: run mootx01 upgrade`. `None` when nothing
/// is pending. `serve`, `drain` and `dream` print it once the posture has
/// resolved and before the estate is opened. The wording is the library's, so
/// the Swift port's `EstateOpenPosture.encryptionPendingNotice` is the same text.
pub fn pending_notice_line(command: &str, posture: &genius_locus_kit::EstateOpenPosture) -> Option<String> {
    posture.encryption_pending_notice().map(|notice| format!("mootx01 {command}: {notice}"))
}

#[cfg(test)]
#[path = "pending_notice_line_tests.rs"]
mod tests;
