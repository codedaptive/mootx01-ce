// codechi:test rit
use std::collections::BTreeMap;

use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;

use super::{levels, text, V2KindLevel};

#[test]
fn a_stored_value_that_names_no_level_is_reported_refused() {
    let rows = BTreeMap::from([("age".to_string(), "80".to_string()), ("event".to_string(), "70".to_string())]);
    let shown = levels(&rows, &FactQualityLevelSetting::KINDS);
    assert_eq!(shown[0], V2KindLevel { kind: "age".into(), level: "80".into(), origin: "setting" });
    let event = shown.iter().find(|level| level.kind == "event").unwrap();
    assert_eq!((event.level.as_str(), event.origin), ("90", "refused"));
    assert!(text(&shown).starts_with(
        "Every fact kind is at 90 (default) except: age 80, event refused (fact extraction stays off until it is set)."));
}
