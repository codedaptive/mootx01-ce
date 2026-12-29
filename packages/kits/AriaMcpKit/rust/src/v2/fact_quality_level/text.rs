use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;

use super::{V2KindLevel, CHANGE_TAKES_EFFECT};

/// The status text: the levels that are not the default (or every kind at
/// 90), then when a change takes effect.
pub fn text(levels: &[V2KindLevel]) -> String {
    let default = FactQualityLevelSetting::DEFAULT_LEVEL;
    let named: Vec<String> = levels
        .iter()
        .filter(|level| level.origin != "default")
        .map(|level| if level.origin == "refused" {
            format!("{} refused (fact extraction stays off until it is set)", level.kind)
        } else {
            format!("{} {}", level.kind, level.level)
        })
        .collect();
    let body = if named.is_empty() {
        format!("Every fact kind is at {default} (default).")
    } else {
        format!("Every fact kind is at {default} (default) except: {}.", named.join(", "))
    };
    format!("{body} {CHANGE_TAKES_EFFECT}")
}
