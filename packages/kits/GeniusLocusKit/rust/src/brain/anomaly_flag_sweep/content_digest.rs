// brain/anomaly_flag_sweep/content_digest.rs — the content digest a roster
// entry is scored under.

/// The content digest a roster entry is scored under: a drawer whose digest
/// differs from its entry has different content than the sum was computed with.
pub(crate) fn content_digest(content: &str) -> String {
    crate::brain::fact_extraction_duty::source_digest(content)
}
