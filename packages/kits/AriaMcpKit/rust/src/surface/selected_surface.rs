use super::*;

/// The one catalog selected for a running binary.
pub(crate) struct SelectedSurface {
    pub(super) tools: serde_json::Value,
    pub(super) registry: crate::v2::registry::V2EffectiveRegistry,
    pub(super) memory_list_cursors: Arc<crate::v2::memory_list::MemoryListCursorStore>,
    pub(super) contradiction_analyses: Arc<Mutex<crate::v2::contradictions::V2ContradictionAnalysisCache>>,
}
