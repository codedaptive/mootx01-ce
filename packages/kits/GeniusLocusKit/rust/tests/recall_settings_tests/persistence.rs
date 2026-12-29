// codechi:test rit
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings, RecallSettingsError};

use super::support::{open_estate, NOW};

#[test]
fn the_coordinators_set_persists_to_the_table_and_reads_back_and_a_restart_installs_it() {
    let mut unpersisted = EstateCoordinator::new();
    assert_eq!(unpersisted.set_recall_effort(CrossEncoderEffort::High, NOW), Err(RecallSettingsError::NotPersisted));
    assert_eq!(unpersisted.recall_settings(), RecallSettings::UNSET);

    let (mut coord, h) = open_estate(0);
    coord.install_recall_settings(&h).unwrap();
    assert_eq!(coord.recall_settings(), RecallSettings::UNSET);
    assert_eq!(coord.set_recall_effort(CrossEncoderEffort::Ultra, NOW),
        Ok(RecallSettings { effort: Some(CrossEncoderEffort::Ultra), candidate_pick: None }));
    assert_eq!(coord.set_candidate_pick(CandidatePick::Legacy, NOW),
        Ok(RecallSettings { effort: Some(CrossEncoderEffort::Ultra), candidate_pick: Some(CandidatePick::Legacy) }));
    let table = coord.preference_table(&h).unwrap();
    assert_eq!(table.value(EstatePreferenceRow::RecallEffort).unwrap().as_deref(), Some("ultra"));
    assert_eq!(table.value(EstatePreferenceRow::RecallCandidatePick).unwrap().as_deref(), Some("legacy"));

    // A restart: a fresh install on the same estate reads the rows.
    coord.set_recall_settings(RecallSettings::UNSET);
    coord.install_recall_settings(&h).unwrap();
    assert_eq!(coord.recall_settings(),
        RecallSettings { effort: Some(CrossEncoderEffort::Ultra), candidate_pick: Some(CandidatePick::Legacy) });

    // A refused row installs unset and is reported; it blocks the other row's
    // set, which writes nothing; setting the refused row itself replaces it.
    table.set(EstatePreferenceRow::RecallEffort, "extreme", NOW).unwrap();
    assert_eq!(coord.install_recall_settings(&h), Err(RecallSettingsError::UnknownEffort("extreme".into())));
    assert_eq!(coord.recall_settings(), RecallSettings::UNSET);
    assert_eq!(coord.set_candidate_pick(CandidatePick::Score, NOW), Err(RecallSettingsError::UnknownEffort("extreme".into())));
    assert_eq!(table.value(EstatePreferenceRow::RecallCandidatePick).unwrap().as_deref(), Some("legacy"));
    assert_eq!(coord.set_recall_effort(CrossEncoderEffort::Medium, NOW),
        Ok(RecallSettings { effort: Some(CrossEncoderEffort::Medium), candidate_pick: Some(CandidatePick::Legacy) }));
}
