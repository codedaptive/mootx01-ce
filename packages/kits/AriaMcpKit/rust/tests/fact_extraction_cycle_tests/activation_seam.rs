// codechi:test rit
//! `activate_and_build_extraction_cycle` with a stub extractor: the cycle it
//! returns, its first-call activation, and its live tracking of the setting.

use std::sync::Arc;

use aria_mcp::{
    activate_and_build_extraction_cycle,
    estate_registry::{EstateOpening, EstateRegistry},
};
use fact_extraction_kit::contract::FactExtractor;
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};

use super::stub_extractor::StubExtractor;

/// Fixed capture and permit stamp for the seeded-estate test.
const NOW: i64 = 1_700_000_000_000;

// ---------------------------------------------------------------------------
// Setting On + stub extractor → cycle is Some
//
// Calls `activate_and_build_extraction_cycle` — the testable seam — with a
// stub FactExtractor. No real model assets or config.json required.
// ---------------------------------------------------------------------------

/// When the estate setting is On and an extractor is supplied,
/// `activate_and_build_extraction_cycle` returns `Some(cycle)`, the first
/// enabled invocation registers the extractor on the coordinator, and on an
/// empty charter-free estate the cycle settles no sources (`Ok(0)`).
///
/// Goes red when:
///   - An enabled invocation skips provider activation.
///   - The `activate_fact_extractor` call is removed (extractor not registered).
///   - The cycle closure is not built (Some returned with wrong body).
///   - `run_fact_extraction_batch` is not called inside the closure.
///   - The cycle reports settled sources, or errors, on an estate with none.
#[test]
fn fact_extraction_cycle_is_some_when_setting_is_on_and_extractor_provided() {
    // No charters and no captures: the estate has no extraction sources.
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let (coord, handle) = (registry.coord, registry.default.handle);

    // The default reads Off (I-27), so provision On explicitly.
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .expect("provision On");
    }

    let extractor: Arc<dyn FactExtractor> = Arc::new(StubExtractor::new());

    // Call the testable seam directly — no config.json, no subprocess.
    let cycle = activate_and_build_extraction_cycle(Arc::clone(&extractor), &coord, handle);

    // 1. The return must be Some.
    assert!(
        cycle.is_some(),
        "setting On with an extractor must produce Some(cycle)"
    );

    // 2. The returned closure activates the extractor on its first call and,
    //    with no sources in the estate, settles none.
    let result = cycle.unwrap()();
    assert_eq!(result, Ok(0), "an estate with no sources settles none");
    assert!(coord
        .lock()
        .unwrap()
        .registered_fact_extractor(&handle)
        .is_some());
}

/// Off then On on one retained cycle: Off settles nothing and registers no
/// extractor; after the live switch to On (with the GLK permit open) the cycle
/// settles every seeded source and the extraction debt reaches zero.
#[test]
fn fact_extraction_cycle_tracks_runtime_preference_without_restart() {
    // No charters: the three seeded drawers are the estate's only sources.
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let (coord, handle) = (registry.coord, registry.default.handle);
    let frames = ["alpha owns a red kayak", "beta lives in Lisbon", "gamma plays the cello"]
        .map(|content| CaptureFrame::new(content, CaptureChannel::Typed, "fec-room",
            LatticeAnchor::new("362.4", None, None, None), "fec-tests", "minilm-v6"));
    {
        let mut coord_guard = coord.lock().unwrap();
        let seeded = coord_guard.capture_batch(&handle, frames.into(), NOW).expect("seed drawers");
        assert!(seeded.iter().all(|drawer| drawer.is_fact_extraction_source()));
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::Off,
                0,
            )
            .expect("provision Off");
    }
    let mut stub = StubExtractor::new();
    stub.coordinator_probe = Some(Arc::downgrade(&coord));
    let extractor: Arc<dyn FactExtractor> = Arc::new(stub);
    let cycle = activate_and_build_extraction_cycle(extractor, &coord, handle)
        .expect("available extractor retains a lazy cycle while Off");
    assert_eq!(cycle().expect("Off is a no-op"), 0);
    assert!(coord
        .lock()
        .unwrap()
        .registered_fact_extractor(&handle)
        .is_none());

    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .expect("provision On");
        coord_guard.permit_fact_extraction_for_testing(&handle, NOW).expect("open permit");
        // Until the cycle registers the extractor, owed sources read as blocked.
        assert_eq!(coord_guard.fact_extraction_work_status(&handle, NOW).unwrap().blocked, 3);
    }
    // Each call returns after one claimed batch with the sources it settled;
    // loop until the debt is paid. The stub's empty answer settles a source
    // as CompletedEmpty, which counts.
    let mut settled = 0;
    for _ in 0..64 {
        settled += cycle().expect("On runs after live preference change");
        if coord.lock().unwrap().duty_debt_at(&handle,
            genius_locus_kit::brain::duty_queue::DutyKind::FactExtraction, NOW).unwrap() == 0 { break; }
    }
    let remaining = coord
        .lock()
        .unwrap()
        .duty_debt_at(&handle, genius_locus_kit::brain::duty_queue::DutyKind::FactExtraction, NOW)
        .expect("debt readable");
    assert_eq!(remaining, 0);
    assert_eq!(settled, 3);
    assert!(coord
        .lock()
        .unwrap()
        .registered_fact_extractor(&handle)
        .is_some());
}
