// codechi:test rit
use std::collections::BTreeMap;

use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings, RecallSettingsError};

use super::support::open_estate;

fn rows(pairs: &[(EstatePreferenceRow, &str)]) -> BTreeMap<EstatePreferenceRow, String> {
    pairs.iter().map(|(row, value)| (*row, value.to_string())).collect()
}

#[test]
fn an_absent_row_is_unset_low_and_score() {
    let (coord, h) = open_estate(0);
    let settings = RecallSettings::read(&coord.preference_table(&h).unwrap()).unwrap();
    assert_eq!(settings, RecallSettings::UNSET);
    assert_eq!(settings.effective_effort(), CrossEncoderEffort::Low);
    assert_eq!(settings.effective_pick(), CandidatePick::Score);
    assert_eq!(RecallSettings::from_rows(&BTreeMap::new()), Ok(RecallSettings::UNSET));
}

#[test]
fn every_value_reads() {
    for level in CrossEncoderEffort::ALL {
        for pick in CandidatePick::ALL {
            assert_eq!(
                RecallSettings::from_rows(&rows(&[(EstatePreferenceRow::RecallEffort, level.as_str()),
                    (EstatePreferenceRow::RecallCandidatePick, pick.as_str())])),
                Ok(RecallSettings { effort: Some(level), candidate_pick: Some(pick) })
            );
        }
    }
}

#[test]
fn an_unknown_level_or_pick_is_refused_with_a_typed_error_naming_the_key() {
    assert_eq!(RecallSettings::from_rows(&rows(&[(EstatePreferenceRow::RecallEffort, "max")])),
        Err(RecallSettingsError::UnknownEffort("max".into())));
    assert_eq!(RecallSettings::from_rows(&rows(&[(EstatePreferenceRow::RecallCandidatePick, "hit_rate")])),
        Err(RecallSettingsError::UnknownCandidatePick("hit_rate".into())));
    assert_eq!(RecallSettings::effort_named("LOW"), Err(RecallSettingsError::UnknownEffort("LOW".into())));
    assert_eq!(RecallSettings::candidate_pick_named(""), Err(RecallSettingsError::UnknownCandidatePick(String::new())));
    assert_eq!(RecallSettingsError::UnknownEffort("3".into()).to_string(), "recall.effort must be low, medium, high or ultra");
    assert_eq!(RecallSettingsError::UnknownCandidatePick("x".into()).to_string(), "recall.candidate_pick must be score or legacy");
    assert_eq!(RecallSettingsError::NotPersisted.to_string(), "recall settings have no estate in this server");
}
