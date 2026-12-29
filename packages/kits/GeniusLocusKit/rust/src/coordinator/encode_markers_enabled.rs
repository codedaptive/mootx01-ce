//! `encode_markers_enabled`: Whether encode-completion audit markers are recorded.

/// Whether encode-completion audit markers are recorded. ON by default;
/// `MOOTX01_ENCODE_MARKERS=off` disables.
/// Because recording is flag-gated, "markers present" is a BUILD INPUT for
/// benchmark artifacts (B2 provenance manifest): an artifact built with
/// recording off cannot yield INGEST/CYCLE timings and must fail loudly at
/// measurement. Read once per process (OnceLock); a per-call re-read would
/// let the result change if the environment changed mid-process.
pub(crate) fn encode_markers_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("MOOTX01_ENCODE_MARKERS").map(|v| v != "off").unwrap_or(true)
    })
}
