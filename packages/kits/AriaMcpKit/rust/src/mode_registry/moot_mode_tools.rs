//! `MootMode`'s tool bundles: core tools, the bundle a tool name infers, and the guide's tool text.

use super::MootMode;

impl MootMode {
    /// Core tools for this mode (advisory; not enforced).
    pub fn core_tools(&self) -> &'static [&'static str] {
        match self {
            MootMode::Recall => &[
                "moot_memory_search", "moot_memory_get", "moot_synthesize",
                "moot_recall_temporal", "moot_recall_precise", "moot_recall_vague",
            ],
            MootMode::Filing => &[
                "moot_file_memory", "moot_file_fact", "moot_link_memories",
                "moot_move_memory", "moot_update_memory",
            ],
            MootMode::Lenses => &["moot_list_lenses"],
            MootMode::Vault  => &[
                "moot_vault_export", "moot_vault_import",
                "moot_palace_import", "moot_json_import",
            ],
            MootMode::Curator => &[
                "moot_confirm_memory", "moot_retire_fact", "moot_review_fact",
                "moot_hunt_contradictions", "moot_review_tunnel",
                "moot_fact_timeline",
            ],
        }
    }

    /// Infer the bundle a tool belongs to by its name prefix, or None when the
    /// tool spans multiple modes (estate-management tools, for example).
    pub fn inferred_bundle(tool_name: &str) -> Option<MootMode> {
        if tool_name == "moot_memory_search"
            || tool_name == "moot_memory_get"
            || tool_name == "moot_synthesize"
            || tool_name.starts_with("moot_recall_")
        {
            return Some(MootMode::Recall);
        }
        if tool_name == "moot_file_memory"
            || tool_name == "moot_file_fact"
            || tool_name == "moot_link_memories"
            || tool_name == "moot_move_memory"
            || tool_name == "moot_update_memory"
            || tool_name == "moot_confirm_memory"
        {
            return Some(MootMode::Filing);
        }
        if tool_name.starts_with("moot_lens_") || tool_name == "moot_list_lenses" {
            return Some(MootMode::Lenses);
        }
        if tool_name.starts_with("moot_vault_")
            || tool_name == "moot_palace_import"
            || tool_name == "moot_json_import"
        {
            return Some(MootMode::Vault);
        }
        if tool_name == "moot_retire_fact"
            || tool_name == "moot_review_fact"
            || tool_name == "moot_hunt_contradictions"
            || tool_name == "moot_review_tunnel"
            || tool_name == "moot_fact_timeline"
        {
            return Some(MootMode::Curator);
        }
        None
    }

    /// Core tools description for the teachme modes guide.
    ///
    /// Returns the core tool list as a comma-joined string. For Lenses,
    /// appends "(plus the moot_lens_* family)" to make the family visible
    /// in the guide without listing every individual lens tool.
    pub fn core_tools_description(&self) -> String {
        match self {
            MootMode::Lenses => "moot_list_lenses (plus the moot_lens_* family)".to_string(),
            _ => {
                let tools = self.core_tools();
                if tools.is_empty() {
                    "(applies broadly)".to_string()
                } else {
                    tools.join(", ")
                }
            }
        }
    }
}
