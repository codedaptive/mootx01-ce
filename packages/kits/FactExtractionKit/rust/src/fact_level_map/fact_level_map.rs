use super::{level_map_refusal, FactLevelResolution, FactLevelRule, FACT_QUALITY_LEVELS};
use crate::fact_router::{is_router_id, json_has_duplicate_keys, json_integer, json_is_well_formed, FactRouterConfig};
use crate::FactExtractionError;
use serde_json::Value;
use std::collections::BTreeMap;

/// A parsed level map: kind → level → its rule. Read as Swift's
/// `FactLevelMap.init(data:)` reads it: `schema_version` 1, `kinds`, an
/// optional `provenance` that is not read, and no other key; a kind is a
/// router id, a level one of `FACT_QUALITY_LEVELS` written as its digits,
/// a rule exactly `strong`, `tA`, `bA` (integers 0..=255, `bA <= tA`) and
/// `tB` (variant → integer 0..=255, never `strong`; empty for "A alone",
/// which requires `bA == tA`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLevelMap {
    pub kinds: BTreeMap<String, BTreeMap<u8, FactLevelRule>>,
}

/// A JSON integer in 0..=255.
fn byte(value: Option<&Value>) -> Option<u8> {
    json_integer(value).filter(|v| (0..=255).contains(v)).map(|v| v as u8)
}

impl FactLevelMap {
    pub const SCHEMA_VERSION: i64 = 1;

    /// Parses the map; any broken rule is `level_map_refusal()`.
    pub fn parse(bytes: &[u8]) -> Result<Self, FactExtractionError> {
        if !json_is_well_formed(bytes) || json_has_duplicate_keys(bytes) {
            return Err(level_map_refusal());
        }
        let root: Value = serde_json::from_slice(bytes).map_err(|_| level_map_refusal())?;
        let root = root.as_object().ok_or_else(level_map_refusal)?;
        if !root.keys().all(|k| matches!(k.as_str(), "schema_version" | "kinds" | "provenance"))
            || json_integer(root.get("schema_version")) != Some(Self::SCHEMA_VERSION)
        {
            return Err(level_map_refusal());
        }
        let mut kinds = BTreeMap::new();
        for (kind, raw_levels) in root.get("kinds").and_then(Value::as_object).ok_or_else(level_map_refusal)? {
            let raw_levels = raw_levels.as_object().filter(|_| is_router_id(kind)).ok_or_else(level_map_refusal)?;
            let mut levels = BTreeMap::new();
            for (name, raw_rule) in raw_levels {
                // The level is written as its decimal digits only (`"90"`, never `"090"` or `"90.0"`).
                let level = FACT_QUALITY_LEVELS.iter().copied().find(|l| l.to_string() == *name).ok_or_else(level_map_refusal)?;
                let rule = raw_rule.as_object().ok_or_else(level_map_refusal)?;
                let mut keys: Vec<&str> = rule.keys().map(String::as_str).collect();
                keys.sort_unstable();
                if keys != ["bA", "strong", "tA", "tB"] {
                    return Err(level_map_refusal());
                }
                let strong = rule["strong"].as_str().filter(|s| is_router_id(s)).ok_or_else(level_map_refusal)?;
                let (t_a, b_a) = (byte(rule.get("tA")).ok_or_else(level_map_refusal)?, byte(rule.get("bA")).ok_or_else(level_map_refusal)?);
                let raw_weak = rule["tB"].as_object().ok_or_else(level_map_refusal)?;
                // An empty tB is "A alone", written with no backup band.
                if b_a > t_a || (raw_weak.is_empty() && b_a != t_a) || raw_weak.contains_key(strong) {
                    return Err(level_map_refusal());
                }
                let mut t_b = BTreeMap::new();
                for (variant, value) in raw_weak {
                    if !is_router_id(variant) {
                        return Err(level_map_refusal());
                    }
                    t_b.insert(variant.clone(), byte(Some(value)).ok_or_else(level_map_refusal)?);
                }
                levels.insert(level, FactLevelRule { strong: strong.to_string(), t_a, b_a, t_b });
            }
            kinds.insert(kind.clone(), levels);
        }
        Ok(Self { kinds })
    }

    /// Checks the map against the package's router: every kind is a template
    /// of some group (exactly one: `FactRouterConfig::parse` refuses a
    /// template in two groups), and every rule names variants of that group
    /// (so only a finder variant: the Jev judge is never a finder). Swift:
    /// `validate(against:)`.
    pub fn validate(&self, config: &FactRouterConfig) -> Result<(), FactExtractionError> {
        for (kind, levels) in &self.kinds {
            let group = config.groups.values().find(|g| g.trusted.contains_key(kind)).ok_or_else(level_map_refusal)?;
            for rule in levels.values() {
                if !group.variants.contains(&rule.strong) || !rule.t_b.keys().all(|v| group.variants.contains(v)) {
                    return Err(level_map_refusal());
                }
            }
        }
        Ok(())
    }

    /// Each template's rule at the level `levels` asks for (the default for a
    /// kind it does not name, or names at a level not offered): that level's
    /// rule, else the next looser level's, else none (the bins cut stays).
    /// Swift: `resolve(levels:config:)`.
    pub fn resolve(&self, levels: &BTreeMap<String, u8>, config: &FactRouterConfig) -> FactLevelResolution {
        FactLevelResolution::resolve(Some(self), levels, config)
    }
}
