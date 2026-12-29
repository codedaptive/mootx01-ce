pub(super) fn manifest_fold_line(folded: &genius_locus_kit_migrations::ManifestPreferenceFoldReport) -> String {
    if folded.found.is_empty() {
        "  ✓ preference table: nothing to move from the estate manifest".to_string()
    } else {
        format!(
            "  ✓ preference table: {} of {} estate manifest setting(s) copied, all {} removed from the manifest ({})",
            folded.copied.len(), folded.found.len(), folded.found.len(), folded.found.join(", "))
    }
}
