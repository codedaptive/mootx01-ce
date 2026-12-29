//! Twin of Swift `WingLexiconBudgetSeamTests`.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::signal_read::{SignalKind, SignalReadRequest, SignalScope, SignalSelector};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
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
    let scratch = crate::scratch::ScratchDir::new("wing-lexicon-budget");
    let path = scratch.join("estate.sqlite");
    let backing: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path.display().to_string(), busy_timeout_secs: 5.0,
        }),
    ).unwrap());
    let estate: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(backing.clone(), NOW, None).unwrap(),
    );
    let handle = coordinator.open(estate, OwnerCredentials::new("wing-lexicon-budget"), 0, 100).unwrap();
    let corpus = crate::attached_corpus::attached_corpus(&coordinator, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    coordinator.register_corpus(&handle, corpus).expect("register_corpus");
    Env { coordinator, handle, backing, _scratch: scratch }
}

fn file(env: &mut Env, wing: &str, count: usize) -> Vec<String> {
    let frames = (0..count).map(|i| {
        let mut frame = CaptureFrame::new(
            format!("{wing} note {i} about the harbour ferry timetable"),
            CaptureChannel::Typed, "notes", LatticeAnchor::udc("100"),
            "wing-lexicon-budget", "deterministic",
        );
        frame.wing = Some(wing.into());
        frame
    }).collect();
    let drawers = env.coordinator.estate_for(&env.handle).unwrap().capture_batch(frames, NOW).unwrap();
    drawers.into_iter().map(|drawer| drawer.id).collect()
}

fn wing_id(env: &Env, name: &str) -> String {
    env.backing.row_store().query("nodes", None, &[], None, None).unwrap().into_iter()
        .find(|row| row.get("depth") == Some(&TypedValue::Int(1))
            && row.get("display_name") == Some(&TypedValue::Text(name.into())))
        .and_then(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(id.to_lowercase()),
            Some(TypedValue::Uuid(id)) => Some(id.to_string()),
            _ => None,
        }).expect("wing node")
}

#[test]
fn lowered_budget_is_shared_by_tail_census_drain_and_reads() {
    let mut env = env();
    env.coordinator.set_wing_lexicon_budget_for_tests(8);
    let mut ids = file(&mut env, "over", 10);
    ids.extend(file(&mut env, "fits", 8));
    let over = wing_id(&env, "over");
    let fits = wing_id(&env, "fits");

    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    let owed: Vec<_> = report.owed_signals.iter()
        .map(|o| (o.scope_id.as_str(), o.lane.as_str(), o.reason.as_str())).collect();
    assert!(owed.contains(&(over.as_str(), "lexicon", "budgetExceeded")), "{owed:?}");
    assert_eq!(report.lexicon_wings, vec![fits.clone()]);
    assert!(!report.completed);

    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 1);
    assert!(env.coordinator.enqueue_duty(&env.handle, DutyKind::WingLexicon, NOW).unwrap());
    let drain = env.coordinator.drain_duty(&env.handle, DutyKind::WingLexicon, NOW).unwrap();
    assert_eq!(drain.units_paid, 0);
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 1);

    let over_read = env.coordinator.query_wing_lexicon(&env.handle, &over, "note", 8).unwrap();
    assert_eq!(over_read.read_receipt.availability, "missing");
    assert_eq!(over_read.read_receipt.coverage.eligible, Some(9));
    let fits_read = env.coordinator.query_wing_lexicon(&env.handle, &fits, "note", 8).unwrap();
    assert_eq!(fits_read.read_receipt.availability, "available");
}

#[test]
fn lowered_budget_caps_the_lexicon_signal_read_cohort() {
    let mut env = env();
    env.coordinator.set_wing_lexicon_budget_for_tests(8);
    let mut ids = file(&mut env, "over", 10);
    ids.sort();
    // Exclude the tenth ID: a budget-plus-one cohort contains only the first nine,
    // whereas the default-sized cohort would include it and block the read.
    ids.pop();
    let read = env.coordinator.query_signal(&env.handle, SignalReadRequest {
        query: "note".into(),
        signal: SignalSelector { kind: SignalKind::Lexicon, model: "ppmi".into(),
            scope: SignalScope::Wing(wing_id(&env, "over")) },
        mode: "only".into(), filter: Filter::IdIn(ids), limit: 8, budget: None,
    }, NOW).unwrap();
    assert_ne!(read.read_receipt.reason.as_deref(), Some("scope_not_fully_authorized"));
    assert_eq!(read.read_receipt.availability, "missing");
}

#[test]
fn default_budget_builds_nine_sources_inline() {
    let mut env = env();
    let ids = file(&mut env, "over", 9);
    let wing = wing_id(&env, "over");
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    assert_eq!(report.lexicon_wings, vec![wing.clone()]);
    assert!(report.completed);
    assert!(report.owed_signals.is_empty());
    let read = env.coordinator.query_wing_lexicon(&env.handle, &wing, "note", 8).unwrap();
    assert_eq!(read.read_receipt.availability, "available");
}
