// codechi:test zit
// The table surface: read-back, prefix families, overwrite, refusal of keys
// outside the declared set, and the declared key list.

use std::collections::BTreeMap;

use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::estate_preference_table::{EstateSettingError, EstateSettingKeys};

use super::support::{memory_table, LATER, NOW};

// ---------------------------------------------------------------------------
// The table surface
// ---------------------------------------------------------------------------

#[test]
fn each_setting_reads_back_families_read_by_prefix_and_an_overwrite_replaces() {
    let table = memory_table();
    assert_eq!(table.setting("consolidation").unwrap(), None);
    assert!(table.settings(EstateSettingKeys::FEATURE_PREFERENCE_PREFIX).unwrap().is_empty());
    for key in EstateSettingKeys::exact() {
        table.set_setting(key, &format!("v-{key}"), NOW).unwrap();
    }
    table.set_setting("feature_preference.lattice-score", r#"{"a":1}"#, NOW).unwrap();
    table.set_setting("device_execution.phone.lattice-score", r#"{"b":2}"#, NOW).unwrap();
    for key in EstateSettingKeys::exact() {
        assert_eq!(table.setting(key).unwrap(), Some(format!("v-{key}")));
    }
    assert_eq!(
        table.settings(EstateSettingKeys::FEATURE_PREFERENCE_PREFIX).unwrap(),
        BTreeMap::from([("feature_preference.lattice-score".to_string(), r#"{"a":1}"#.to_string())])
    );
    assert_eq!(
        table.settings(EstateSettingKeys::DEVICE_EXECUTION_PREFIX).unwrap(),
        BTreeMap::from([("device_execution.phone.lattice-score".to_string(), r#"{"b":2}"#.to_string())])
    );
    table.set_setting("consolidation", "off", LATER).unwrap();
    assert_eq!(table.setting("consolidation").unwrap().as_deref(), Some("off"));
    // The closed rows and the settings do not see each other.
    assert!(table.values().unwrap().is_empty());
}

#[test]
fn a_key_outside_the_declared_set_is_refused_with_nothing_written() {
    let table = memory_table();
    for key in [
        "fact_judge_jev.key", "fact_judge_jev.switch", "recall.effort", "fact_extraction.level.person_name",
        "lane_weights", "embedding_provider", "feature_preference.", "device_execution.", "preferences.settings_imported",
    ] {
        assert_eq!(table.set_setting(key, "x", NOW), Err(EstateSettingError::NotASetting(key.to_string())));
        assert_eq!(
            table.set_settings(&[("consolidation".into(), "off".into()), (key.into(), "x".into())], NOW),
            Err(EstateSettingError::NotASetting(key.to_string()))
        );
    }
    assert_eq!(table.setting("consolidation").unwrap(), None);
    assert!(!table.exists().unwrap());
    assert_eq!(EstateSettingError::NotASetting("lane_weights".into()).to_string(), "'lane_weights' is not an estate setting");
}

#[test]
fn the_declared_keys_are_the_nine_switches_the_floor_and_the_modes_config() {
    assert_eq!(EstatePreferenceKey::FactExtraction.default_value(), EstatePreferenceValue::Off);
    let mut expected: Vec<&str> = EstatePreferenceKey::ALL.iter().map(|key| key.as_str()).collect();
    expected.extend(["fact_confidence_floor", "modes_config"]);
    assert_eq!(EstateSettingKeys::exact(), expected);
    assert_eq!(EstateSettingKeys::PREFIXES, ["feature_preference.", "device_execution."]);
    assert!(EstateSettingKeys::contains("device_execution.mac.fact-extraction"));
    assert!(!EstateSettingKeys::contains("fact_extraction.judge"));
}
