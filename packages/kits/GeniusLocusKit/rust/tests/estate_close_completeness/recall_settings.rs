// codechi:test rit
//! Swift twin: `Tests/Integration/GeniusLocusKitIntegrationTests/EstateCloseRecallSettingsTests.swift`.

use std::sync::Arc;

use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::{CandidatePick, RecallSettings, RecallSettingsError};
use genius_locus_kit::GeniusLocusKitError;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;

use super::support::{open_over, provision, NOW};

#[test]
fn close_clears_the_recall_settings_slot_it_holds() {
    let (mut coord, a) = provision();
    coord.install_recall_settings(&a).expect("install recall settings");
    let b = open_over(&mut coord, Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()));

    assert_eq!(coord.close(&b), Ok(()));
    assert_eq!(coord.persisted_recall_settings(), Ok(Some(RecallSettings::UNSET)));

    assert_eq!(coord.close(&a), Ok(()));
    assert_eq!(
        (
            coord.persisted_recall_settings(),
            coord.set_recall_effort(CrossEncoderEffort::High, NOW),
            coord.set_candidate_pick(CandidatePick::Legacy, NOW),
        ),
        (
            Ok(None),
            Err(RecallSettingsError::NotPersisted),
            Err(RecallSettingsError::NotPersisted),
        )
    );
}

#[test]
fn close_resets_the_recall_settings_in_force_it_installed() {
    let (mut coord, a) = provision();
    coord.install_recall_settings(&a).expect("install recall settings");
    coord.set_recall_effort(CrossEncoderEffort::Ultra, NOW).expect("set effort");
    coord.set_candidate_pick(CandidatePick::Legacy, NOW).expect("set candidate pick");

    assert_eq!(coord.close(&a), Ok(()));
    let _b = open_over(&mut coord, Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()));

    assert_eq!(coord.recall_settings(), RecallSettings::UNSET);
    assert_eq!(coord.recall_settings().effective_effort(), CrossEncoderEffort::Low);
    assert_eq!(coord.recall_settings().effective_pick(), CandidatePick::Score);
}

#[test]
fn closing_a_handle_not_open_answers_estate_not_open() {
    let (mut coord, a) = provision();
    coord.install_recall_settings(&a).expect("install recall settings");
    let b = open_over(&mut coord, Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()));

    assert_eq!(coord.close(&b), Ok(()));
    assert_eq!(
        coord.close(&b),
        Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: b.estate_uuid })
    );
    assert_eq!(coord.persisted_recall_settings(), Ok(Some(RecallSettings::UNSET)));
}
