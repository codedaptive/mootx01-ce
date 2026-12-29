//! Twin of Swift `ImportTailLSABudgetTests`.
//! Four sources exceed both budgets through their test seams: the wing LSA
//! matrix budget, lowered for the calling thread with
//! `corpus_kit_providers::with_scoped_lsa_max_cells_on_this_thread` (the build
//! runs on that thread), and the coordinator's wing-lexicon document budget,
//! lowered to three, the smallest it takes.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};
use uuid::Uuid;

const NOW: i64 = 1_790_000_100_000;

struct Env {
    coordinator: EstateCoordinator,
    handle: EstateHandle,
    backing: Arc<dyn Storage>,
    _scratch: crate::scratch::ScratchDir,
}

fn env() -> Env {
    let mut coordinator = EstateCoordinator::new();
    let scratch = crate::scratch::ScratchDir::new("import-tail-lsa-budget");
    let path = scratch.join("estate.sqlite");
    let backing: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path.display().to_string(), busy_timeout_secs: 5.0,
        }),
    ).unwrap());
    let estate: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(backing.clone(), NOW, None).unwrap(),
    );
    let handle = coordinator.open(estate, OwnerCredentials::new("import-tail-lsa-budget"), 0, 100).unwrap();
    let corpus = crate::attached_corpus::attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    coordinator.register_corpus(&handle, corpus).expect("register_corpus");
    Env { coordinator, handle, backing, _scratch: scratch }
}

#[test]
fn import_tail_reports_an_over_budget_lsa_wing_owed_and_succeeds() {
    let env = env();
    env.coordinator.set_wing_lexicon_budget_for_tests(3);
    let frames = (0..4).map(|i| {
        let mut frame = CaptureFrame::new(
            format!("ledger entry term{i} filed"), CaptureChannel::Typed, "ledger",
            LatticeAnchor::udc("100"), "import-tail-lsa-budget", "deterministic",
        );
        frame.wing = Some("archive".into());
        frame
    }).collect();
    let drawers = env.coordinator.estate_for(&env.handle).unwrap().capture_batch(frames, NOW).unwrap();
    let ids: Vec<_> = drawers.into_iter().map(|drawer| drawer.id).collect();
    // Each source carries its own `term{i}`, so the matrix is four documents by at least four
    // terms, 16 cells or more: a 15-cell budget refuses it.
    let report = corpus_kit_providers::with_scoped_lsa_max_cells_on_this_thread(15, || {
        env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
            &["lsa".into(), "lexicon".into()], false, None, NOW)
    }).expect("the tail reports, it does not fail");
    let wing = env.backing.row_store().query("nodes", None, &[], None, None).unwrap().into_iter()
        .find(|row| row.get("depth") == Some(&TypedValue::Int(1))
            && row.get("display_name") == Some(&TypedValue::Text("archive".into())))
        .and_then(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(id.to_lowercase()),
            Some(TypedValue::Uuid(id)) => Some(id.to_string()),
            _ => None,
        }).expect("wing node");
    assert!(!report.completed);
    assert_eq!(report.touched_wings, vec![wing.clone()]);
    assert!(report.lexicon_wings.is_empty() && report.rebuilt_wings.is_empty());
    let owed: Vec<_> = report.owed_signals.iter()
        .map(|o| (o.scope_id.as_str(), o.lane.as_str(), o.reason.as_str())).collect();
    assert!(owed.contains(&(wing.as_str(), "lsa", "full_vocabulary_matrix_budget")), "{owed:?}");
    assert!(owed.contains(&(wing.as_str(), "lexicon", "budgetExceeded")), "{owed:?}");
}
