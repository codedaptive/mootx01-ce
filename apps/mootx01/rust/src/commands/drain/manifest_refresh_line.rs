//! commands/drain/manifest_refresh_line.rs — `manifest_refresh_line`, the stderr line for drain's manifest refresh.

use genius_locus_kit_migrations::ManifestRefreshOutcome;

/// For `refresh_current_manifest`, Written names the format and schema;
/// AlreadyMatched and Pending are silent. On error drain prints the fatal
/// line before closing the estate and exiting 1.
pub(super) fn manifest_refresh_line<E: std::fmt::Display>(outcome: &Result<ManifestRefreshOutcome, E>) -> Option<String> {
    match outcome {
        Ok(ManifestRefreshOutcome::Written) => Some(format!(
            "mootx01 drain: estate manifest refreshed (format {}, schema {})",
            genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
            genius_locus_kit_migrations::composite_schema_version()
        )),
        Ok(ManifestRefreshOutcome::AlreadyMatched | ManifestRefreshOutcome::Pending) => None,
        Err(e) => Some(format!("mootx01 drain fatal: estate migration/wiring failed: {e}")),
    }
}
