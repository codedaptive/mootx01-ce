// codechi:test rit
//! commands/preference/tests/validate.rs — refusals: an unknown key, a bad value, and the quality
//! level rows refused by `validate` and by `apply` alike.

use crate::commands::preference::apply::apply;
use crate::commands::preference::open_estate::open_estate;
use crate::commands::preference::operation::Operation;
use crate::commands::preference::validate::validate;

#[test]
fn unknown_key_and_bad_value_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let estate = open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let get = Operation::Get { key: "bogus".into() };
    let err = apply(&get, &estate.coordinator, &estate.handle).unwrap_err();
    assert_eq!(
        err,
        "unknown preference 'bogus'; allowed: fact-extraction, fact_extraction, consolidation, contradiction_sweep, cross_encoder_routing, maintenance, adaptive_recall, fact_extractor, chest_contradiction_candidates, chest_recall_diversity, fact_extraction.judge, fact_extraction.threshold_mode, fact_extraction.receipt_bypass, fact_extraction.extractor_unit, fact_extraction.level.<kind>, runtime_memory_budget_bytes, feature_preference.<taskId>, device_execution.<deviceId>.<taskId>"
    );
    let set = Operation::Set { key: "consolidation".into(), value: "maybe".into() };
    let err = apply(&set, &estate.coordinator, &estate.handle).unwrap_err();
    assert_eq!(err, "invalid value 'maybe' for 'consolidation'; allowed: on, off");
}

#[test]
fn the_quality_level_rows_set_get_and_refuse_through_the_preferences_table() {
    let dir = tempfile::tempdir().unwrap();
    let estate = open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let run = |operation: Operation| apply(&operation, &estate.coordinator, &estate.handle);
    let get = |key: &str| Operation::Get { key: key.into() };
    let set = |key: &str, value: &str| Operation::Set { key: key.into(), value: value.into() };
    assert_eq!(run(get("fact_extraction.level.age")).unwrap(), "90\n");
    assert_eq!(run(set("fact_extraction.level.age", "80")).unwrap(), "fact_extraction.level.age 80\n");
    assert_eq!(run(get("fact_extraction.level.age")).unwrap(), "80\n");
    for (key, value, message) in [
        ("fact_extraction.level.age", "70", "invalid level '70' for fact kind 'age'; allowed: 95, 90, 85, 80, 75"),
        ("fact_extraction.level.not_a_kind", "90", "unknown fact kind 'not_a_kind'"),
        ("fact_extraction.level.", "90", "unknown fact kind ''"),
    ] {
        assert_eq!(validate(&set(key, value)).unwrap_err(), message);
        assert_eq!(run(set(key, value)).unwrap_err(), message);
    }
    assert_eq!(estate.coordinator.preference_table(&estate.handle).unwrap().quality_level_rows().unwrap(),
        std::collections::BTreeMap::from([("age".to_string(), "80".to_string())]));
}
