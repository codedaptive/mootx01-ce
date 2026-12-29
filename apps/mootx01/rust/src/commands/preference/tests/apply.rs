// codechi:test rit
//! commands/preference/tests/apply.rs — `apply` operations: set, get and list round trips, and the
//! fact chain's rows through the preferences table.

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, FactQualityLevelSetting};
use genius_locus_kit::EstatePreferenceKey;

use crate::commands::preference::apply::apply;
use crate::commands::preference::open_estate::open_estate;
use crate::commands::preference::operation::Operation;
use crate::commands::preference::PREFERENCE_TABLE_KEYS;

use crate::test_support::ConfigurationOverrideReset;

#[test]
fn set_then_get_round_trips_consolidation_off() {
    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p|p.into_inner());
    let config = tempfile::tempdir().unwrap();
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(config.path().to_path_buf()));
    let _reset = ConfigurationOverrideReset;
    let dir = tempfile::tempdir().unwrap();
    let estate = open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let set = Operation::Set { key: "consolidation".into(), value: "off".into() };
    assert_eq!(apply(&set, &estate.coordinator, &estate.handle).unwrap(), "consolidation off\n");
    let get = Operation::Get { key: "consolidation".into() };
    assert_eq!(apply(&get, &estate.coordinator, &estate.handle).unwrap(), "off\n");
    let list = apply(&Operation::List, &estate.coordinator, &estate.handle).unwrap();
    assert!(list.starts_with("fact-extraction off\nfact_extraction off\nconsolidation off\n"), "{list}");
    assert_eq!(list.lines().count(), EstatePreferenceKey::ALL.len()+5+PREFERENCE_TABLE_KEYS.len()+FactQualityLevelSetting::KINDS.len());
    assert!(list.contains("fact_extraction.level.age 90\nfact_extraction.level.assignment 90\n"), "{list}");
    assert!(list.contains("fact_extraction.judge default\nfact_extraction.threshold_mode default\nfact_extraction.receipt_bypass default\nfact_extraction.extractor_unit default\n"), "{list}");
    assert!(list.contains("feature_preference.lattice-score "));
    assert!(list.contains("device_execution.<deviceId>.<taskId> "));
    assert!(list.contains("runtime_memory_budget_bytes "));
    let key="device_execution.phone.lattice-score";
    let raw=r#"{"deviceId":"phone","taskId":"lattice-score","mode":"defer","localBudget":"mobile","remoteWaitMillis":100,"fallback":"remainDeferred"}"#;
    apply(&Operation::Set {key:key.into(),value:raw.into()},&estate.coordinator,&estate.handle).unwrap();
    model_runtime_kit::write_memory_preference(config.path(),8*1024*1024*1024).unwrap();
    let reopened=open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let listed=apply(&Operation::List,&reopened.coordinator,&reopened.handle).unwrap();
    assert!(listed.contains(&format!("{key} ")));
    assert!(listed.contains("runtime_memory_budget_bytes 8589934592\n"));
}

#[test]
fn the_two_fact_chain_rows_set_get_and_refuse_through_the_preferences_table() {
    let dir = tempfile::tempdir().unwrap();
    let estate = open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let get = |key: &str| apply(&Operation::Get { key: key.into() }, &estate.coordinator, &estate.handle);
    assert_eq!(get("fact_extraction.judge").unwrap(), "default\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.judge".into(), value: "on".into() },
        &estate.coordinator, &estate.handle).unwrap(), "fact_extraction.judge on\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.threshold_mode".into(), value: "curves".into() },
        &estate.coordinator, &estate.handle).unwrap(), "fact_extraction.threshold_mode curves\n");
    assert_eq!(get("fact_extraction.judge").unwrap(), "on\n");
    assert_eq!(estate.coordinator.preference_table(&estate.handle).unwrap()
        .value(EstatePreferenceRow::FactThresholdMode).unwrap().as_deref(), Some("curves"));
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.judge".into(), value: "yes".into() },
        &estate.coordinator, &estate.handle).unwrap_err(), "invalid value 'yes' for 'fact_extraction.judge'; allowed: on, off");
    assert_eq!(get("fact_extraction.judge").unwrap(), "on\n");
    // The receipt bypass row: unset prints `default` (off), on and off are taken, anything else refused.
    assert_eq!(get("fact_extraction.receipt_bypass").unwrap(), "default\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.receipt_bypass".into(), value: "on".into() },
        &estate.coordinator, &estate.handle).unwrap(), "fact_extraction.receipt_bypass on\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.receipt_bypass".into(), value: "yes".into() },
        &estate.coordinator, &estate.handle).unwrap_err(), "invalid value 'yes' for 'fact_extraction.receipt_bypass'; allowed: on, off");
    assert_eq!(estate.coordinator.preference_table(&estate.handle).unwrap()
        .value(EstatePreferenceRow::FactReceiptBypass).unwrap().as_deref(), Some("on"));
    // The extractor unit row: unset prints `default` (gpu), gpu and neural_engine taken, anything else refused.
    assert_eq!(get("fact_extraction.extractor_unit").unwrap(), "default\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.extractor_unit".into(), value: "neural_engine".into() },
        &estate.coordinator, &estate.handle).unwrap(), "fact_extraction.extractor_unit neural_engine\n");
    assert_eq!(apply(&Operation::Set { key: "fact_extraction.extractor_unit".into(), value: "cpu".into() },
        &estate.coordinator, &estate.handle).unwrap_err(),
        "invalid value 'cpu' for 'fact_extraction.extractor_unit'; allowed: gpu, neural_engine");
}
