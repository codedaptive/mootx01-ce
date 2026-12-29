// codechi:test rit
//! Public Q03 wing-scoped LSA integration, mirrored by P04WingLSARecallTests.swift.

use std::collections::HashMap;
use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::{default_ensemble, scoped_lsa::{ScopedBuildRequest, ScopedLsaDocument, ScopedLsaIndex}};
use genius_locus_kit::{EstateCoordinator, EstateHandle, Drawer};
use genius_locus_kit::signal_read::{SignalKind, SignalReadError, SignalReadRequest, SignalReadResult,
    SignalScope, SignalSelector};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use serde::Deserialize;
use uuid::Uuid;

const NOW: i64 = 1_800_000_000_000;

#[derive(Deserialize)]
struct Source { key: String, id: String, text: String, sensitivity: String, eligible: bool }
#[derive(Deserialize)]
struct Wing { key: String, sources: Vec<Source> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Edit { source_key: String, replacement_text: String }
#[derive(Deserialize)]
struct Fixture { query: String, wings: Vec<Wing>, edit: Edit }
fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P04-wing-lsa.json"))
        .expect("shared P04 Q03 fixture")
}

/// A SQLite path in its own scratch directory, removed with the file's
/// WAL/SHM sidecars when the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(String, #[allow(dead_code)] crate::scratch::ScratchDir);
impl TempDb {
    fn new() -> Self {
        let scratch = crate::scratch::ScratchDir::new("p04-wing-lsa");
        Self(scratch.file("estate.sqlite"), scratch)
    }
}

struct Env {
    fixture: Fixture,
    coordinator: EstateCoordinator,
    handle: EstateHandle,
    corpus: Arc<CorpusContentEngine>,
    captures: HashMap<String, Drawer>,
    wing_ids: HashMap<String, String>,
    _db: TempDb,
}

fn sensitivity(value: &str) -> AdjectiveSensitivity {
    match value {
        "elevated" => AdjectiveSensitivity::Elevated,
        "restricted" => AdjectiveSensitivity::Restricted,
        "secret" => AdjectiveSensitivity::Secret,
        _ => AdjectiveSensitivity::Normal,
    }
}

fn env() -> Env {
    let fixture = fixture();
    let db = TempDb::new();
    let store = Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("SQLite estate"));
    let storage = store.storage().expect("estate storage");
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p04-wing-lsa-tests"), 0, 100).expect("open");

    let corpus = attached_corpus(&coordinator, &handle, default_ensemble());
    register_attached(&mut coordinator, &handle, corpus.clone());

    let mut captures = HashMap::new();
    for wing in &fixture.wings {
        for source in &wing.sources {
            let mut frame = CaptureFrame::new(&source.text, CaptureChannel::Typed, "p04-wing-lsa",
                LatticeAnchor::udc("000"), "p04-tests", "lsa-v1");
            frame.wing = Some(wing.key.clone());
            frame.sensitivity = sensitivity(&source.sensitivity);
            // Q03 consumes fixture text and membership, not SSC facts or the wing lexicon.
            let captured = coordinator.estate_for(&handle).unwrap().capture(frame, NOW).expect("capture fixture row");
            let mut stable = captured.clone();
            stable.id = source.id.clone();
            stable.lineage_id = Uuid::parse_str(&source.id).expect("fixed source id");
            store.add_drawer(&stable, NOW).expect("install stable fixture ID");
            store.expunge_gated(&captured.id, "p04-tests",
                Some("Remove temporary row used to resolve fixture room"), NOW, true,
                AdjectiveSensitivity::Secret, false).expect("remove temporary capture");
            assert!(corpus.index_content(&source.id, NOW).expect("index corpus source"),
                "fixture source {} must index", source.id);
            captures.insert(source.key.clone(), stable);
        }
    }
    let rows = storage.row_store().query("nodes", Some(&StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("nodes", "depth"), TypedValue::Int(1)),
        StoragePredicate::IsNull(Column::new("nodes", "tombstoned_hlc")),
    ])), &[], None, None).expect("read wing nodes");
    let mut wing_ids = HashMap::new();
    for row in rows {
        let Some(TypedValue::Text(name)) = row.get("display_name") else { continue };
        let id = match row.get("id") {
            Some(TypedValue::Uuid(id)) => id.to_string().to_lowercase(),
            Some(TypedValue::Text(id)) => id.to_lowercase(),
            _ => continue,
        };
        wing_ids.insert(name.to_lowercase(), id);
    }
    Env { fixture, coordinator, handle, corpus, captures, wing_ids, _db: db }
}

fn query(env: &Env, wing_ids: &[String], limit: usize, expected: Option<&str>) -> Result<SignalReadResult, SignalReadError> {
    env.coordinator.query_scoped_lsa(&env.handle, &env.fixture.query, wing_ids,
        &Filter::All(vec![]), limit, None, expected)
}

fn query_signal(env: &Env, scope: SignalScope, limit: usize) -> Result<SignalReadResult, SignalReadError> {
    env.coordinator.query_signal(&env.handle, SignalReadRequest {
        query: env.fixture.query.clone(),
        signal: SignalSelector { kind: SignalKind::Dense, model: "lsa".into(), scope },
        mode: "only".into(), filter: Filter::All(vec![]), limit, budget: None,
    }, NOW)
}

fn build(env: &Env, key: &str, now: i64) -> corpus_kit_providers::scoped_lsa::ScopedBuildReport {
    env.coordinator.rebuild_wing_lsa(&env.handle, &env.wing_ids[key], now, 32).expect("rebuild wing")
}

#[test]
fn q03_reads_distinct_wing_bases_and_fuses_local_ranks() {
    let env = env();
    let engineering = &env.wing_ids["engineering"];
    let operations = &env.wing_ids["operations"];
    let e = build(&env, "engineering", NOW);
    let o = build(&env, "operations", NOW);
    assert!(e.completed && e.requested == 2 && e.covered == 2, "Restricted/Secret must not enter Engineering basis");
    assert!(o.completed && o.requested == 2 && o.covered == 2, "Restricted/Secret must not enter Operations basis");

    let single = query(&env, std::slice::from_ref(engineering), 4, None).expect("single-wing Q03");
    assert_eq!(single.read_receipt.scope, genius_locus_kit::signal_read::SignalScope::Wing(engineering.clone()));
    assert!(single.read_receipt.generation.is_some());
    assert!(single.items.iter().any(|item| item.content.contains("exponential backoff")));
    assert!(single.items.iter().all(|item| !item.content.contains("Restricted") && !item.content.contains("Secret")));
    let signal_single = query_signal(&env, SignalScope::Wing(engineering.clone()), 4)
        .expect("public selected-signal Q03 route");
    assert!(signal_single.items.iter().any(|item| item.content.contains("exponential backoff")));
    let operations_single = query(&env, std::slice::from_ref(operations), 4, None).expect("Operations Q03");

    let multi = query(&env, &[engineering.clone(), operations.clone()], 2, None).expect("multi-wing Q03");
    assert!(multi.read_receipt.generation.is_none(), "wing bases have independent coordinates");
    let generations = multi.read_receipt.scope_generations.as_ref().expect("per-wing generations");
    assert_eq!(generations.len(), 2);
    assert!(generations.contains_key(engineering) && generations.contains_key(operations));
    assert_ne!(ScopedLsaIndex::model_id(engineering).unwrap(), ScopedLsaIndex::model_id(operations).unwrap());
    assert!(multi.items.iter().any(|item| item.content.contains("exponential backoff")));
    assert!(multi.items.iter().any(|item| item.content.contains("supervisor restarts")));
    assert!(multi.items.iter().all(|item| !item.content.contains("Restricted") && !item.content.contains("Secret")));
    let signal_multi = query_signal(&env, SignalScope::Estate, 2).expect("public multi-wing Q03 route");
    assert!(signal_multi.items.iter().any(|item| item.content.contains("exponential backoff")));
    assert!(signal_multi.items.iter().any(|item| item.content.contains("supervisor restarts")));
    for item in &multi.items {
        let expected: f64 = [&single, &operations_single].iter().map(|read| {
            read.items.iter().position(|candidate| candidate.id == item.id)
                .map(|rank| 1.0 / (61 + rank) as f64).unwrap_or(0.0)
        }).sum();
        assert!((item.score - expected).abs() < 1e-12,
            "multi-wing score must sum independent per-wing ranks, never coordinates");
    }
}

#[test]
fn editing_one_source_rebuilds_only_its_wing() {
    let env = env();
    build(&env, "engineering", NOW);
    build(&env, "operations", NOW);
    let operations_before = query(&env, std::slice::from_ref(&env.wing_ids["operations"]), 4, None)
        .expect("operations before edit").read_receipt.generation;
    let source = env.fixture.wings.iter().flat_map(|wing| &wing.sources)
        .find(|source| source.key == env.fixture.edit.source_key).expect("edit source");
    let mut frame = CaptureFrame::new(&env.fixture.edit.replacement_text, CaptureChannel::Typed,
        "p04-wing-lsa", LatticeAnchor::udc("000"), "p04-tests", "lsa-v1");
    frame.wing = Some("engineering".into());
    frame.lineage_id = Some(Uuid::parse_str(&source.id).unwrap());
    let updated = env.coordinator.capture(&env.handle, frame, NOW + 1).expect("edit source through capture");
    assert!(env.corpus.index_content(&updated.id, NOW + 1).expect("index updated source"),
        "the edited source must index");
    let report = build(&env, "engineering", NOW + 1);
    assert!(report.completed && report.requested == 2);
    let engineering = query(&env, std::slice::from_ref(&env.wing_ids["engineering"]), 8, None)
        .expect("engineering after edit");
    assert!(engineering.items.iter().all(|item| !item.content.contains("exponential backoff")));
    assert!(engineering.items.iter().all(|item| item.id != source.id));
    let operations = query(&env, std::slice::from_ref(&env.wing_ids["operations"]), 4, None)
        .expect("operations after edit");
    assert_eq!(operations.read_receipt.generation, operations_before);
    assert!(operations.items.iter().any(|item| item.content.contains("supervisor restarts")));
}

#[test]
fn cancelled_shadow_revalidation_keeps_the_old_generation_readable() {
    let env = env();
    let engineering = &env.wing_ids["engineering"];
    build(&env, "engineering", NOW);
    let before = query(&env, std::slice::from_ref(engineering), 4, None).expect("old public generation");
    let (storage, vectors, _) = env.corpus.scoped_lsa_resources();
    let index = ScopedLsaIndex::new(storage, vectors);
    let documents: Vec<_> = env.fixture.wings[0].sources.iter().filter(|source| source.eligible)
        .map(|source| ScopedLsaDocument { id: source.id.clone(), revision: 1,
            digest: corpus_kit::content::content_digest(&source.text), text: source.text.clone() }).collect();
    let mut checks = 0;
    let report = index.build_wing_lsa(&ScopedBuildRequest { wing_id: engineering.clone(),
        membership_revision: "cancel-after-shadow".into(), max_documents: 4, now_millis: NOW + 1 },
        &documents, || { checks += 1; Ok(checks < 3) }).expect("cancel shadow publication");
    assert!(!report.completed && report.old_generation == before.read_receipt.generation);
    assert_eq!(report.reason.as_deref(), Some("changed_or_cancelled"));
    let after = query(&env, std::slice::from_ref(engineering), 4, None).expect("old generation still serves");
    assert_eq!(after.read_receipt.generation, before.read_receipt.generation);
    assert!(after.items.iter().any(|item| item.content.contains("exponential backoff")));
}

#[test]
fn wrong_wing_generation_is_refused() {
    let env = env();
    build(&env, "engineering", NOW);
    build(&env, "operations", NOW);
    build(&env, "operations", NOW + 1);
    let operations = query(&env, std::slice::from_ref(&env.wing_ids["operations"]), 4, None)
        .expect("operations generation").read_receipt.generation.expect("published generation");
    let engineering = query(&env, std::slice::from_ref(&env.wing_ids["engineering"]), 4, None)
        .expect("engineering generation").read_receipt.generation.expect("published generation");
    assert_ne!(engineering, operations, "the deliberately second Operations generation must differ");
    let error = query(&env, std::slice::from_ref(&env.wing_ids["engineering"]), 4, Some(&operations))
        .expect_err("generation from another wing cannot serve this query");
    assert!(matches!(error, SignalReadError::Underlying(message) if message.contains("generation mismatch")));
}

#[test]
fn automatic_missing_basis_and_repeated_maintenance_are_scoped() {
    let env = env();
    assert!(env.coordinator.maintain_scoped_lsa(&env.handle, NOW).unwrap());
    let mut wings: Vec<_> = env.wing_ids.values().cloned().collect(); wings.sort();
    let before = query(&env, &wings, 10, None).unwrap();
    assert!(env.coordinator.maintain_scoped_lsa(&env.handle, NOW + 1000).unwrap());
    let after = query(&env, &wings, 10, None).unwrap();
    assert_eq!(before.read_receipt.scope_generations, after.read_receipt.scope_generations);
    let empty = env.coordinator.rebuild_derived_signals(&env.handle, Some(&[]), None, &["dense".into()], false, None, NOW).unwrap();
    assert!(empty.completed && empty.touched_wings.is_empty() && empty.rebuilt_wings.is_empty());
}

#[test]
fn import_tail_rebuilds_only_the_sources_wing() {
    let env = env();
    let source = env.fixture.wings.iter().find(|w| w.key == "engineering").unwrap().sources.iter().find(|s| s.eligible).unwrap();
    let selected = &env.captures[&source.key];
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(std::slice::from_ref(&selected.id)), None, &["dense".into()], false, None, NOW).unwrap();
    assert_eq!(report.touched_wings, vec![env.wing_ids["engineering"].clone()]);
    assert_eq!(report.rebuilt_wings, report.touched_wings);
}
