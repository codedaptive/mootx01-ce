use super::LearnFrame;

impl LearnFrame {
    /// Create a `LearnFrame` from a source and reference handle, defaulting
    /// `mode` to `ByReference` and `refresh_policy` to `Weekly`.
    pub fn new(
        source: crate::source_catalog_entry::SourceCatalogEntry,
        handle: impl Into<String>,
    ) -> Self {
        Self {
            source,
            handle: handle.into(),
            mode: crate::learned_reference::LearnMode::ByReference,
            refresh_policy: crate::learned_reference::RefreshPolicy::Weekly,
        }
    }
}
