// codechi:test rit
//! Recipe parity for explicit signals. Four behaviours are pinned: a missing signal is
//! returned as unavailable without a balanced fallback; an invalid signal mode propagates
//! rather than being treated as an unknown preset; balanced and unknown presets keep direct
//! unshaped results; assisted routing falls back to the identical balanced source result.
//! Reads the GeniusLocusKit fixture `P01-signal-only.json`.
use std::collections::HashMap;
use std::sync::Arc;
use cognition_kit::shaped_recall;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;
use serde::Deserialize;

const NOW: i64 = 1_700_000_000;
#[derive(Deserialize)]
struct Source { text: String, wing: String }
#[derive(Deserialize)]
struct Fixture { query: String, model_alias: String, sources: Vec<Source>, invalid_modes: Vec<String> }
fn estate() -> (EstateCoordinator, EstateHandle, Fixture) {
    let fixture: Fixture = serde_json::from_str(include_str!(
        "../../../GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json")).unwrap();
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("p01-recipe-owner"), 0, 100).unwrap();
    for source in &fixture.sources {
        let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, "p01-recipe",
            LatticeAnchor::udc("000"), "p01-tests", "p01-test");
        frame.wing = Some(source.wing.clone());
        coord.capture(&handle, frame, NOW).unwrap();
    }
    (coord, handle, fixture)
}
fn request(fixture: &Fixture, mode: &str) -> SignalReadRequest {
    SignalReadRequest {
        query: fixture.query.clone(),
        signal: SignalSelector { kind: SignalKind::Dense, model: fixture.model_alias.clone(), scope: SignalScope::Estate },
        mode: mode.to_string(), filter: Filter::Unconfirmed, limit: 10, budget: None,
    }
}

#[test]
fn signal_availability_survives_recipe_without_fallback() {
    let (coord, handle, fixture) = estate();
    let output = shaped_recall::run_signal(&coord, &handle, request(&fixture, "only"), NOW + 1, &HashMap::new()).unwrap();
    let result = output.selected_signal_result.as_ref().expect("explicit signal result");
    assert!(result.items.is_empty());
    assert!(output.matches.is_empty());
    assert_ne!(output.applied_preset, "balanced");
    assert_eq!(result.read_receipt.availability, "missing");
    assert_eq!(result.read_receipt.fallback, "none");
    assert_eq!(output.read_receipt.as_ref(), Some(&result.read_receipt));
}

#[test]
fn invalid_signal_mode_is_not_an_unknown_preset() {
    let (coord, handle, fixture) = estate();
    for mode in &fixture.invalid_modes {
        assert!(shaped_recall::run_signal(&coord, &handle, request(&fixture, mode), NOW + 1, &HashMap::new()).is_err(),
            "explicit mode {mode:?} must not become balanced");
    }
}

#[test]
fn legacy_balanced_and_unknown_presets_keep_unshaped_results() {
    let (coord, handle, fixture) = estate();
    let mut frame = RecallFrame::new(vec![request(&fixture, "only").filter]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(10);
    frame.ordering = Ordering::ByEventTimeDesc;
    let direct = coord.recall_scored(&handle,
        GLKRecallRequest::new(frame, GLKRecallMode::UnionBest, GLKRecallScoring::MatrixAware,
            10, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal).with_query_text(&fixture.query),
        NOW + 1).unwrap();
    assert!(!direct.hits.is_empty(), "backward compatibility requires a nonempty control");
    for preset in ["balanced", "not-a-known-preset"] {
        let output = shaped_recall::run(&coord, &handle, &fixture.query, preset, request(&fixture, "only").filter,
            10, NOW + 1, &HashMap::new(), None).unwrap();
        assert_eq!(output.applied_preset, "balanced");
        assert_eq!(output.matches.iter().map(|x| &x.id).collect::<Vec<_>>(), direct.hits.iter().map(|x| &x.id).collect::<Vec<_>>());
        assert_eq!(output.matches.iter().map(|x| x.score).collect::<Vec<_>>(), direct.hits.iter().map(|x| x.score.final_score as f64).collect::<Vec<_>>());
        assert!(output.selected_signal_result.is_none());
        assert!(output.read_receipt.is_none());
    }
}

#[test]
fn assisted_routing_fallback_preserves_sources() {
    let (coord, handle, fixture) = estate();
    let base = shaped_recall::run(&coord, &handle, &fixture.query, "balanced", request(&fixture, "only").filter,
        10, NOW + 1, &HashMap::new(), None).unwrap();
    assert!(!base.matches.is_empty());
    for preset in shaped_recall::ASSISTED_PRESET_NAMES {
        use genius_locus_kit::signal_read::SignalScope;
        let scope = match *preset {
            "topic_routed" => SignalScope::Room("00000000-0000-4000-8000-000000000001".into()),
            "lexicon_expanded" => SignalScope::Wing("00000000-0000-4000-8000-000000000001".into()),
            _ => SignalScope::Estate,
        };
        let (output, receipt) = shaped_recall::run_assisted(&coord, &handle, &fixture.query, preset, scope,
            request(&fixture, "only").filter, 10, NOW + 1, &HashMap::new(), None).unwrap();
        assert_eq!(output.matches.iter().map(|m| (&m.id,m.score)).collect::<Vec<_>>(),
            base.matches.iter().map(|m| (&m.id,m.score)).collect::<Vec<_>>());
        assert_eq!(receipt.status, "unavailable"); assert_eq!(receipt.fallback, "balanced");
    }
}
