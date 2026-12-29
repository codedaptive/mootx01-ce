use std::collections::BTreeMap;

use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;

use super::V2KindLevel;

/// Each of `kinds`' level and origin over `rows` (kind → stored text).
pub fn levels(rows: &BTreeMap<String, String>, kinds: &[&str]) -> Vec<V2KindLevel> {
    let default = FactQualityLevelSetting::DEFAULT_LEVEL.to_string();
    kinds
        .iter()
        .map(|kind| match rows.get(*kind) {
            None => V2KindLevel { kind: kind.to_string(), level: default.clone(), origin: "default" },
            Some(text) if FactQualityLevelSetting::level_named(text).is_some() =>
                V2KindLevel { kind: kind.to_string(), level: text.clone(), origin: "setting" },
            Some(_) => V2KindLevel { kind: kind.to_string(), level: default.clone(), origin: "refused" },
        })
        .collect()
}
