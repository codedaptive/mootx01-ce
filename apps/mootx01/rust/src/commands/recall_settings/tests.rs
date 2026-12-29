// codechi:test rit
//! commands/recall_settings/tests.rs — tests of the recall setting commands.

use super::*;
use genius_locus_kit::estate_preference_table::EstatePreferenceRow;

#[test]
fn show_set_and_refuse_with_the_swift_ports_words() {
    let dir = tempfile::tempdir().unwrap();
    let estate = crate::commands::preference::open_estate(&dir.path().join("estate.sqlite")).unwrap();
    let table = estate.coordinator.preference_table(&estate.handle).unwrap();
    let now = 1_790_000_000_000;
    assert_eq!(render(RecallSettingKind::Effort, None, &table, now).unwrap(), "low (default)\n");
    assert_eq!(render(RecallSettingKind::CandidatePick, None, &table, now).unwrap(), "score (default)\n");
    assert_eq!(render(RecallSettingKind::Effort, Some("ultra"), &table, now).unwrap(), "recall_effort ultra\n");
    assert_eq!(render(RecallSettingKind::CandidatePick, Some("legacy"), &table, now).unwrap(), "candidate_pick legacy\n");
    assert_eq!(render(RecallSettingKind::Effort, None, &table, now).unwrap(), "ultra\n");
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("ultra"));
    assert_eq!(render(RecallSettingKind::Effort, Some("max"), &table, now).unwrap_err(),
        "recall.effort must be low, medium, high or ultra");
    assert_eq!(render(RecallSettingKind::CandidatePick, Some("hit_rate"), &table, now).unwrap_err(),
        "recall.candidate_pick must be score or legacy");
    assert_eq!(render(RecallSettingKind::Effort, None, &table, now).unwrap(), "ultra\n");
}
