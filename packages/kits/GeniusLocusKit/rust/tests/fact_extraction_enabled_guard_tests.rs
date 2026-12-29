// codechi:test rit
// The fact-extraction enabled guard: set_fact_extraction_enabled is the one
// writer of the feature_preference.fact-extraction row's `enabled`; the generic
// setters refuse a change of it and the table refuses the key outright.
// Swift twin: FactExtractionEnabledGuardTests.swift.

use std::sync::Arc;

use genius_locus_kit::estate_preference_table::EstateSettingError;
use genius_locus_kit::local_execution_eligibility::{DutyEligibility, LocalExecutionRequest};
use genius_locus_kit::preferred_worker::FeaturePreference;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

const NOW: i64 = 1_700_000_000_000;
const KEY: &str = "feature_preference.fact-extraction";
const REFUSAL: &str = "invalid derivation: feature_preference.fact-extraction is set only through set_fact_extraction_enabled";
/// The stored row the stored-row cases start from: enabled, with a profile and
/// a policy that are not the defaults.
const STORED: &str = r#"{"taskId":"fact-extraction","enabled":true,"desiredQualityProfile":"large","upgradePolicy":{"mode":"disabled","workKeys":[],"maximumSourcesPerBatch":7}}"#;

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut kit = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = kit.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("guard"), 0, 100).unwrap();
    (kit, handle)
}

fn stored(kit: &EstateCoordinator, handle: &EstateHandle) -> Option<FeaturePreference> {
    kit.worker_preference_json(handle, KEY).unwrap().map(|raw| serde_json::from_str(&raw).unwrap())
}

/// Store `STORED`: enabled first through the one writer, then the profile and
/// policy through a generic write that keeps `enabled`.
fn store_enabled_row(kit: &EstateCoordinator, handle: &EstateHandle) {
    kit.set_fact_extraction_enabled(handle, true, NOW).unwrap();
    kit.set_worker_preference_json(handle, KEY, STORED, NOW).unwrap();
}

/// What the fact-extraction gate answers for a background batch: Disabled with
/// `featureDisabled` when shut; with no worker configured and no input
/// provider an open gate admits as `legacyHostAdmission`.
fn gate(kit: &EstateCoordinator, handle: &EstateHandle) -> (bool, &'static str) {
    let report = kit.local_execution_eligibility(handle, "fact-extraction", LocalExecutionRequest::BackgroundBatch).unwrap();
    (report.eligibility == DutyEligibility::Disabled, report.reason)
}

#[test]
fn set_fact_extraction_enabled_opens_and_closes_the_gate_and_keeps_the_other_fields() {
    let shut = (true, "featureDisabled");
    let open = (false, "legacyHostAdmission");
    // (row stored first, the enabled set, the gate after, the row after as
    // (enabled, desired_quality_profile, maximum_sources_per_batch)).
    let rows = [
        (false, true, open, (true, None, 1)),
        (false, false, shut, (false, None, 1)),
        (true, false, shut, (false, Some("large"), 7)),
        (true, true, open, (true, Some("large"), 7)),
    ];
    for (stored_first, enabled, gate_after, row_after) in rows {
        let (kit, handle) = open_estate();
        assert_eq!(gate(&kit, &handle), shut, "fresh");
        if stored_first { store_enabled_row(&kit, &handle); }
        kit.set_fact_extraction_enabled(&handle, enabled, NOW).unwrap();
        assert_eq!(gate(&kit, &handle), gate_after, "stored={stored_first} enabled={enabled}");
        let row = kit.feature_preference(&handle, "fact-extraction").unwrap();
        assert_eq!((row.enabled, row.desired_quality_profile.as_deref(), row.upgrade_policy.maximum_sources_per_batch), row_after,
            "stored={stored_first} enabled={enabled}");
        assert_eq!(row.task_id, "fact-extraction");
    }
}

#[derive(Clone, Copy, Debug)]
enum Via { FeaturePreference, WorkerPreferenceJson }

fn write_generic(kit: &EstateCoordinator, handle: &EstateHandle, via: Via, enabled: bool) -> Result<(), String> {
    let mut preference: FeaturePreference = serde_json::from_str(STORED).unwrap();
    preference.enabled = enabled;
    match via {
        Via::FeaturePreference => kit.set_feature_preference(handle, &preference, NOW),
        Via::WorkerPreferenceJson => kit.set_worker_preference_json(handle, KEY, &serde_json::to_string(&preference).unwrap(), NOW),
    }
}

#[test]
fn generic_setters_refuse_a_change_of_enabled() {
    // (via, row stored first, the enabled the write asks for). An absent row
    // reads as enabled false, so asking for true is a change; the stored row is
    // enabled, so asking for false is.
    let rows = [
        (Via::FeaturePreference, false, true),
        (Via::WorkerPreferenceJson, false, true),
        (Via::FeaturePreference, true, false),
        (Via::WorkerPreferenceJson, true, false),
    ];
    for (via, stored_first, enabled) in rows {
        let (kit, handle) = open_estate();
        if stored_first { store_enabled_row(&kit, &handle); }
        let before = kit.worker_preference_json(&handle, KEY).unwrap();
        assert_eq!(write_generic(&kit, &handle, via, enabled), Err(REFUSAL.to_string()), "{via:?} stored={stored_first}");
        assert_eq!(kit.worker_preference_json(&handle, KEY).unwrap(), before, "{via:?} stored={stored_first} wrote");
        assert_eq!(stored(&kit, &handle).map(|row| row.enabled), stored_first.then_some(true), "{via:?} stored={stored_first}");
    }
}

#[test]
fn generic_setters_pass_a_policy_edit_with_enabled_unchanged() {
    // (via, row stored first, the enabled the write asks for, matching the stored row's).
    let rows = [
        (Via::FeaturePreference, false, false),
        (Via::WorkerPreferenceJson, false, false),
        (Via::FeaturePreference, true, true),
        (Via::WorkerPreferenceJson, true, true),
    ];
    for (via, stored_first, enabled) in rows {
        let (kit, handle) = open_estate();
        if stored_first { kit.set_fact_extraction_enabled(&handle, true, NOW).unwrap(); }
        assert_eq!(write_generic(&kit, &handle, via, enabled), Ok(()), "{via:?} stored={stored_first}");
        let row = stored(&kit, &handle).unwrap();
        assert_eq!((row.enabled, row.desired_quality_profile.as_deref(), row.upgrade_policy.maximum_sources_per_batch),
            (enabled, Some("large"), 7), "{via:?} stored={stored_first}");
    }
}

#[test]
fn table_set_setting_refuses_the_fact_extraction_key() {
    let refused = Err(EstateSettingError::WrittenOnlyBySetter(KEY.to_string()));
    // (stored first, the rows a set_settings call carries beside the key).
    let rows: [(bool, &[(&str, &str)]); 4] = [
        (false, &[]),
        (true, &[]),
        (false, &[("consolidation", "off")]),
        (true, &[("consolidation", "off")]),
    ];
    for (stored_first, beside) in rows {
        let (kit, handle) = open_estate();
        if stored_first { store_enabled_row(&kit, &handle); }
        let before = kit.worker_preference_json(&handle, KEY).unwrap();
        let table = kit.preference_table(&handle).unwrap();
        let mut batch: Vec<(String, String)> = beside.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        batch.push((KEY.to_string(), r#"{"taskId":"fact-extraction","enabled":false}"#.to_string()));
        assert_eq!(table.set_setting(KEY, &batch[batch.len() - 1].1, NOW), refused, "stored={stored_first}");
        assert_eq!(table.set_settings(&batch, NOW), refused, "stored={stored_first} beside={beside:?}");
        assert_eq!(kit.worker_preference_json(&handle, KEY).unwrap(), before, "stored={stored_first} wrote");
        assert_eq!(table.setting("consolidation").unwrap(), None, "stored={stored_first} beside={beside:?} wrote");
    }
    assert_eq!(EstateSettingError::WrittenOnlyBySetter(KEY.into()).to_string(),
        "'feature_preference.fact-extraction' is set only through set_fact_extraction_enabled");
}

#[test]
fn set_fact_extraction_enabled_on_a_closed_estate() {
    let (mut kit, handle) = open_estate();
    kit.close(&handle).unwrap();
    let not_open = Err(format!("estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()));
    for enabled in [true, false] {
        assert_eq!(kit.set_fact_extraction_enabled(&handle, enabled, NOW), not_open, "enabled={enabled}");
        let mut preference = FeaturePreference::enabled("fact-extraction");
        preference.enabled = enabled;
        assert_eq!(kit.set_feature_preference(&handle, &preference, NOW), not_open, "enabled={enabled}");
    }
}
