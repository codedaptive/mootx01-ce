//! `SelectedSurface`'s constructor and catalog accessors. `decode` is in `selected_surface_decode`.

use super::*;

impl SelectedSurface {
    /// Select the sole projected v2 catalog. The memory adapter flag does not
    /// alter this surface; vault availability controls its gated operations.
    pub(crate) fn selected(vault_on: bool, memory_on: bool) -> Self {
        {
            let _ = memory_on;
            let registry = crate::v2::catalog::selected_registry_with_vault(vault_on);
            Self {
                tools: crate::v2::catalog::selected_tools_for_registry(&registry),
                registry,
                memory_list_cursors: Arc::new(crate::v2::memory_list::MemoryListCursorStore::new()),
                contradiction_analyses: Arc::new(Mutex::new(crate::v2::contradictions::V2ContradictionAnalysisCache::new())),
            }
        }

    }

    pub(crate) fn catalog(&self) -> &serde_json::Value {
        &self.tools
    }

    pub(crate) fn registry(&self) -> &crate::v2::registry::V2EffectiveRegistry {
        &self.registry
    }

    pub(crate) fn capability_digest(&self) -> String {
        crate::v2::capability_digest::registry_capability_digest(&self.registry)
    }

    /// Return the keys advertised by this selected catalog. `decode` uses it
    /// only to reject unknown names; each typed decoder checks the arguments.
    pub(crate) fn accepted_arg_keys(&self, name: &str) -> Option<HashSet<String>> {
        let tools = self.tools.as_array()?;
        let tool = tools
            .iter()
            .find(|tool| tool["name"].as_str() == Some(name))?;
        let properties = tool["inputSchema"]["properties"].as_object()?;
        Some(properties.keys().cloned().collect())
    }
}
