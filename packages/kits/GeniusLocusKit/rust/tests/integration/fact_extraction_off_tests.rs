use std::{collections::BTreeMap, sync::{Arc, atomic::AtomicUsize}};
use genius_locus_kit::{brain::duty_queue::DutyKind, estate_preference::{EstatePreferenceKey, EstatePreferenceValue},
    lattice_scoring::LatticeScorerActivation, lattice_suggestion_adapter::LatticeScorePolicy, EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog};
use super::fact_extraction_off_support::{assert_extraction_off, capture, estate, CountingExtractor, NOW};
use super::lattice_off_fixture::Scorer;

/// The preferences-table row the fact-extraction gate reads (ADR 0224).
const ROW: &str = "feature_preference.fact-extraction";

/// One closed-gate case per estate state:`$setup` writes what the estate holds before
/// the extraction surfaces are read, and every surface must read off.
macro_rules! estate_case {
    ($name:ident, $setup:expr) => {
        #[test]
        fn $name() {
            let (mut kit, handle, store) = estate();
            let setup: fn(&EstateCoordinator, &EstateHandle) = $setup;
            setup(&kit, &handle);
            assert_extraction_off(&mut kit, &handle, store.as_ref());
        }
    };
}
estate_case!(fact_extraction_off_fresh, |_, _| {});
// A stored `fact_extraction = "on"` with no preference row: the gate does not read that key.
estate_case!(fact_extraction_off_stored_on, |kit, handle| kit
    .provision_preference(handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, NOW).unwrap());
estate_case!(fact_extraction_off_row_disabled, |kit, handle| kit
    .set_worker_preference_json(handle, ROW, r#"{"taskId":"fact-extraction","enabled":false}"#, NOW).unwrap());

/// The row switched enabled through `set_fact_extraction_enabled`, not the test
/// seam, opens the gate: the captured drawer is not reported disabled. A shut
/// gate moves it to `disabled` (1) with reason `featureDisabled`.
#[test]
fn fact_extraction_opens_when_the_row_is_enabled() {
    let (mut kit, handle, _) = estate();
    kit.set_fact_extraction_enabled(&handle, true, NOW).unwrap();
    capture(&mut kit, &handle);
    kit.activate_fact_extractor(Arc::new(CountingExtractor::new(Arc::new(AtomicUsize::new(0)))), "fact-off", &handle).unwrap();
    let status = kit.fact_extraction_work_status(&handle, NOW).unwrap();
    assert_eq!(status.disabled, 0);
    assert_ne!(status.worker_reason.as_deref(), Some("featureDisabled"));
}

fn lattice_scores_with_fact_extraction_off(stored_off: bool) {
        let (mut kit, handle, _) = estate();
        if stored_off {
            kit.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::Off, NOW).unwrap();
        }
        let source = capture(&mut kit, &handle);
        let catalog = LatticeLabelCatalog::new("fact-off-catalog", &"a".repeat(64), "en", 1,
            vec![LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()])]);
        let policy = LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(), policy_revision: "v1".into(),
            quality_ranks: BTreeMap::from([("test".into(), 1)]), minimum_score_by_profile: BTreeMap::from([("test".into(), 0.85)]) };
        kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: Arc::new(Scorer), catalog, policy }).unwrap();
        assert!(kit.enqueue_duty(&handle, DutyKind::LatticeScore, NOW).unwrap(), "stored_off={stored_off}");
        assert_eq!(kit.drain_duty(&handle, DutyKind::LatticeScore, NOW).unwrap().units_paid, 1, "stored_off={stored_off}");
        let scores = kit.review_active_lattice_scores(&handle, &[source]).unwrap();
        assert_eq!(scores.iter().map(|score| score.suggested_code.as_str()).collect::<Vec<_>>(), vec!["600"], "stored_off={stored_off}");
}

macro_rules! lattice_case {
    ($name:ident, $stored_off:expr) => {
        #[test]
        fn $name() { lattice_scores_with_fact_extraction_off($stored_off); }
    };
}
lattice_case!(lattice_scores_with_fact_extraction_off_fresh, false);
lattice_case!(lattice_scores_with_fact_extraction_off_stored, true);
