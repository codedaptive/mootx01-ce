// FactQualityLevelSetting: the per-fact-kind quality level setting's keys, levels and kinds.

/// The per-fact-kind quality level setting: a Jev confidence level per fact
/// kind, stored as one `fact_extraction.level.<kind>` row per kind set.
pub struct FactQualityLevelSetting;

impl FactQualityLevelSetting {
    /// The row key prefix; the kind follows it.
    pub const KEY_PREFIX: &'static str = "fact_extraction.level.";
    /// The levels, strictest first; FactExtractionKit's `FACT_QUALITY_LEVELS`.
    pub const LEVELS: [u8; 5] = fact_extraction_kit::FACT_QUALITY_LEVELS;
    /// A kind's level while its row is absent.
    pub const DEFAULT_LEVEL: u8 = fact_extraction_kit::FACT_QUALITY_DEFAULT_LEVEL;
    /// The fact kinds a level can be set for: the finder templates of the
    /// shipped router (`kgf_router_config_v2.json`, 19 `fact` and 20 `factoid`
    /// templates), in name order. Kept here rather than read from the
    /// installed package so a level can be set before a package is installed
    /// and from surfaces that cannot see it; a test pins it to the router
    /// config's templates. A package kind outside the list routes at the
    /// default level.
    pub const KINDS: [&'static str; 39] = [
        "age", "assignment", "assistant_info", "attribute", "birthday", "characteristic", "commitment",
        "configuration", "confirmation", "contact", "correction", "decision", "education", "event", "health",
        "identifier", "issue", "item_state", "marital_status", "metric", "name_link", "occupation", "origin",
        "physical", "possession", "preference", "procedure", "project_status", "purchase", "rationale",
        "relationship", "residence", "routine", "rule_policy", "schedule", "terms", "tool_behavior", "work_event",
        "work_location",
    ];

    /// The row key of `kind`.
    pub fn key(kind: &str) -> String {
        format!("{}{kind}", Self::KEY_PREFIX)
    }

    /// The level `text` names, written as its decimal digits, or `None`.
    pub fn level_named(text: &str) -> Option<u8> {
        Self::LEVELS.iter().copied().find(|level| level.to_string() == text)
    }
}
