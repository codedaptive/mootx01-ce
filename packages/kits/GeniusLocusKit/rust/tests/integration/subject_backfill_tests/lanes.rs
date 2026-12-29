// The drain lanes: the dark subject-backfill lane, the always-rendered
// fact-extraction lane and the corpus-only derived-signal lanes.

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::DrainStatus;

use super::support::{open_estate, seed_debt, NOW};

#[test]
fn dark_lane_default_sweep_refuses_and_lane_absent() {
    let (coord, handle) = open_estate();
    seed_debt(&coord, &handle, 2);
    // DARK-LANE PIN: by default no producer is registered anywhere in
    // production Rust — the sweep refuses…
    let err = coord.subject_backfill_sweep(&handle, 10, NOW);
    assert!(err.is_err(), "sweep must refuse while the lane is dark");
    // …and the drain lane does not render (barrier safety).
    let drains = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    assert!(
        !drains.iter().any(|d| d.name == DrainStatus::SUBJECT_BACKFILL_NAME),
        "subject_backfill lane must not render without a rider: {drains:?}"
    );
}

/// The fact_extraction lane is ALWAYS rendered (extractor or not) and its
/// pending is the bit-28 row debt, so a caller settles an estate on product
/// state: draining while drawers are owed, idle once none are. Twin of the
/// Swift `factExtractionLaneReportsRowDebtWithoutAnExtractor`.
#[test]
fn fact_extraction_lane_reports_row_debt_without_an_extractor() {
    let (coord, handle) = open_estate();
    coord.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    coord.provision_preference(&handle, genius_locus_kit::EstatePreferenceKey::FactExtraction,
        genius_locus_kit::EstatePreferenceValue::On, NOW).unwrap();

    // Empty estate: lane present, nothing owed, idle.
    let empty = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    let empty_lane = empty
        .iter()
        .find(|d| d.name == DrainStatus::FACT_EXTRACTION_NAME)
        .expect("fact_extraction lane must always render");
    assert_eq!(empty_lane.pending, 0);
    assert!(!empty_lane.is_draining());

    // Two filed memories, no extractor registered: pending is the debt count
    // and the detail names the missing extractor.
    seed_debt(&coord, &handle, 2);
    {
        let estate = coord.estate_for(&handle).unwrap();
        assert_eq!(estate.count_fact_extraction_debt().unwrap(), 2);
    }
    let drains = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    let lane = drains
        .iter()
        .find(|d| d.name == DrainStatus::FACT_EXTRACTION_NAME)
        .expect("fact_extraction lane must always render");
    assert_eq!(lane.pending, 2, "pending must be the bit-28 row debt: {drains:?}");
    assert_eq!(lane.in_flight, 0);
    assert!(lane.is_draining());
    assert_eq!(
        lane.detail.as_deref(),
        Some("no extractor registered; upgrades owed: 0; ready: 0, deferred: 0, waiting resource: 0, disabled: 0, running: 0, partial: 0, retrying: 0, blocked: 2, rejected: 0, not applicable: 0, empty: 0")
    );
    assert!(
        DrainStatus::encode_settled(&drains),
        "fact row debt must not extend the corpus-only detached finisher"
    );
}

/// The derived-signal lanes of `drain_statuses_at`: rendered while a Corpus is
/// registered, absent on a bare estate, idle when nothing is owed, and never a
/// reason for `encode_settled` to read false. Twin of Swift
/// `lanesRenderWithCorpusOnly`.
#[test]
fn derived_signal_lanes_render_with_a_corpus_only() {
    const LANES: [&str; 4] = [DrainStatus::RETRAIN_BASIS_NAME, DrainStatus::WING_LEXICON_NAME,
        DrainStatus::ROOM_TOPICS_NAME, DrainStatus::LATTICE_SCORE_NAME];
    let (mut coord, handle) = open_estate();
    let bare: Vec<String> = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses").into_iter().map(|d| d.name).collect();
    for name in LANES {
        assert!(!bare.iter().any(|n| n == name), "{name} must not render without a corpus");
    }
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    coord.register_vector_store(&handle, corpus.shared_vector_store());
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    let drains = coord.drain_statuses_at(&handle, NOW).expect("drain_statuses");
    for name in LANES {
        let lane = drains.iter().find(|d| d.name == name).unwrap_or_else(|| panic!("{name} lane must render with a corpus"));
        assert_eq!(lane.pending, 0, "{name} owes nothing on an empty estate");
        assert!(!lane.is_draining());
        assert!(lane.detail.as_deref().unwrap_or("").starts_with("signal: "));
    }
    assert!(DrainStatus::encode_settled(&drains), "the derived-signal lanes never gate the encode barrier");
    assert_eq!(coord.reclaim_stale_duty_jobs(&handle).expect("reclaim"), 0, "nothing is claimed on a fresh estate");
}
