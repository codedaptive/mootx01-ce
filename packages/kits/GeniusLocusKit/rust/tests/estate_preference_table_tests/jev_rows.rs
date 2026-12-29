// codechi:test rit
// Jev rows: only `set_jev_judge` writes the switch and the key, every change is
// checked first, and each row written appends one audit event with no value.

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};

use super::support::{audit_events, memory_table, CANNED_KEY, NOW};

#[test]
fn the_jev_judge_setting_is_off_by_default_checks_every_change_first_and_never_returns_the_key() {
    use genius_locus_kit::estate_preference_table::{JevJudgeSettingError, JevJudgeSettingState};
    let (table, storage) = memory_table();
    let state = |judge, origin, key_set| JevJudgeSettingState { judge, origin, key_set };
    assert_eq!(table.jev_judge_state().unwrap(), state("off", "default", false));
    // Every refusal writes nothing.
    assert_eq!(table.set_jev_judge(None, None, false, true, NOW), Err(JevJudgeSettingError::NothingToChange));
    assert_eq!(table.set_jev_judge(Some("on"), Some(CANNED_KEY), true, true, NOW), Err(JevJudgeSettingError::KeyAndClear));
    assert_eq!(table.set_jev_judge(Some("yes"), Some(CANNED_KEY), false, true, NOW), Err(JevJudgeSettingError::UnknownSwitch));
    assert_eq!(table.set_jev_judge(Some("on"), Some("  \n"), false, true, NOW), Err(JevJudgeSettingError::EmptyKey));
    assert_eq!(table.set_jev_judge(Some("on"), Some("two words"), false, true, NOW), Err(JevJudgeSettingError::InvalidKey));
    assert_eq!(table.set_jev_judge(Some("on"), Some("caf\u{e9}"), false, true, NOW), Err(JevJudgeSettingError::InvalidKey));
    assert!(table.values().unwrap().is_empty());
    // A key is stored trimmed; the state shows only that it is set.
    let shown = table.set_jev_judge(Some("on"), Some(&format!(" {CANNED_KEY}\n")), false, true, NOW).unwrap();
    assert_eq!(shown, state("on", "setting", true));
    assert!(!format!("{shown:?} {}", shown.line()).contains(CANNED_KEY));
    assert_eq!(shown.line(), "jev_judge on (setting); key set");
    assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap().as_deref(), Some(CANNED_KEY));
    assert_eq!(table.set_jev_judge(None, None, true, true, NOW).unwrap(), state("on", "setting", false));
    assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap(), None);
    // A switch row that names nothing reads off, refused. Written straight to
    // the row store: no setter writes a value outside on and off.
    storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, BTreeMap::from([
        ("key".to_string(), TypedValue::Text("fact_judge_jev.switch".into())),
        ("value".to_string(), TypedValue::Text("maybe".into())),
        ("updated_at".to_string(), TypedValue::Text("2026-10-06T00:00:00Z".into())),
    ]), &["key".to_string()]).unwrap();
    assert_eq!(table.jev_judge_state().unwrap(), state("off", "refused", false));
    // No refusal text carries the key.
    for error in [JevJudgeSettingError::UnknownSwitch, JevJudgeSettingError::EmptyKey, JevJudgeSettingError::InvalidKey,
                  JevJudgeSettingError::KeyAndClear, JevJudgeSettingError::NothingToChange,
                  JevJudgeSettingError::PlaintextKeyRefused, JevJudgeSettingError::JevRowNeedsJevSetter] {
        assert!(!error.to_string().contains(CANNED_KEY));
    }
}

/// Swift twin: `EstatePreferenceTableTests.jevRowsNeedTheJevSetter`.
#[test]
fn the_generic_setter_refuses_the_jev_rows_and_only_set_jev_judge_writes_them() {
    let (table, storage) = memory_table();
    assert!(table.set(EstatePreferenceRow::JevJudgeKey, CANNED_KEY, NOW).is_err());
    assert!(table.set_all(&[(EstatePreferenceRow::RecallEffort, "high".into()),
                            (EstatePreferenceRow::JevJudgeSwitch, "on".into())], NOW).is_err());
    assert!(table.write(&[
        (EstatePreferenceRow::JevJudgeSwitch.as_str().into(), "on".into()),
        (EstatePreferenceTable::SETTINGS_IMPORTED_KEY.into(), "1".into()),
    ], NOW).is_err());
    assert!(table.values().unwrap().is_empty());
    assert!(!table.settings_imported().unwrap());
    assert!(audit_events(&storage).is_empty());
    // The key row set through set_jev_judge cannot be removed unaudited.
    table.set_jev_judge(None, Some(CANNED_KEY), false, true, NOW).unwrap();
    let audited = audit_events(&storage).len();
    assert!(table.remove(EstatePreferenceRow::JevJudgeKey).is_err());
    assert!(table.remove(EstatePreferenceRow::JevJudgeSwitch).is_err());
    assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap().as_deref(), Some(CANNED_KEY));
    assert_eq!(audit_events(&storage).len(), audited);
}

/// Swift twin: `EstatePreferenceTableTests.jevWritesAreAudited`.
#[test]
fn turning_jev_on_and_off_and_setting_and_clearing_the_key_each_write_one_audit_event_with_no_value() {
    use genius_locus_kit::estate_preference_table::JevJudgeSettingError;
    let estate_id = uuid::Uuid::new_v4();
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(estate_id, BackendConfiguration::InMemory)));
    let table = EstatePreferenceTable::new(Arc::clone(&storage));
    // A recall setting raises no audit event.
    table.set(EstatePreferenceRow::RecallEffort, "high", NOW).unwrap();
    assert!(audit_events(&storage).is_empty());
    let steps: [(Option<&str>, Option<&str>, bool, &str); 4] = [
        (Some("on"), None, false, "fact_judge_jev.switch=on"),
        (None, Some(CANNED_KEY), false, "fact_judge_jev.key=set"),
        (Some("off"), None, false, "fact_judge_jev.switch=off"),
        (None, None, true, "fact_judge_jev.key=cleared"),
    ];
    for (count, (judge, key, clear, reason)) in steps.into_iter().enumerate() {
        table.set_jev_judge(judge, key, clear, true, NOW + count as i64 * 1_000).unwrap();
        let events = audit_events(&storage);
        assert_eq!(events.len(), count + 1, "one event per change: {reason}");
        let event = events.last().unwrap();
        assert_eq!(event.verb, EstatePreferenceTable::JEV_AUDIT_VERB);
        assert_eq!(event.actor, EstatePreferenceTable::JEV_AUDIT_ACTOR);
        assert_eq!(event.reason.as_deref(), Some(reason));
        assert_eq!((event.estate_uuid, event.row_id), (estate_id, estate_id));
        assert_eq!((event.before_adjective, event.before_operational, event.before_provenance), (Some(0), Some(0), Some(0)));
        assert_eq!((event.after_adjective, event.after_operational, event.after_provenance), (0, 0, 0));
    }
    assert!(!format!("{:?}", audit_events(&storage)).contains(CANNED_KEY));
    // Two rows in one change: two events.
    table.set_jev_judge(Some("on"), Some(CANNED_KEY), false, true, NOW + 10_000).unwrap();
    let reasons: Vec<Option<String>> = audit_events(&storage).iter().rev().take(2).rev().map(|e| e.reason.clone()).collect();
    assert_eq!(reasons, vec![Some("fact_judge_jev.switch=on".to_string()), Some("fact_judge_jev.key=set".to_string())]);
    // A refused change writes no event.
    assert_eq!(table.set_jev_judge(Some("yes"), None, false, true, NOW), Err(JevJudgeSettingError::UnknownSwitch));
    assert_eq!(audit_events(&storage).len(), 6);
}
