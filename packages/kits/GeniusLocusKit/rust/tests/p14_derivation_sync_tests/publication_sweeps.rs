// codechi:test rit
// G9-G11: fact publication, the held drawer and the qualification row each
// admit exactly A16 on the producer.
// Past 150 lines: the G9-G11 tests and the state seeders only they use.

use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

use convergence_kit::FederationRelay;
use fact_extraction_kit::{FactExtractor, FactQualificationMode, FactQualificationPolicy};
use genius_locus_kit::derivations::{DerivationResult, DerivationStore};
use locus_kit::{adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor, frames::CaptureFrame};
use persistence_kit::TypedValue;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::{admitted_raws, assert_declared_set, sweep_outcomes};

/// Writes state raw `raw` into a drawer's adjective bitmap through the public row
/// store, keeping its sensitivity tier. The coordinator reads drawers from storage,
/// so the seeded state is the state its gates see.
fn seed_drawer_state(peer: &Peer, drawer_id: &str, raw: i64) {
    let row = rows(peer, "drawers").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(drawer_id.into()))).unwrap();
    let prior = match row.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(n) | TypedValue::Int(n)) => *n,
        other => panic!("missing adjective bitmap: {other:?}"),
    };
    peer.storage.row_store().update("drawers",
        BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap((prior & !63) | raw))]),
        &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("drawers", "id"), TypedValue::Text(drawer_id.into()))).unwrap();
}

/// Captures `text` as a typed drawer on a fresh producer, seeded to state raw `raw`
/// before any extraction runs. Returns the producer and the drawer id.
fn captured_at_state(text: &str, raw: i64) -> (Peer, String) {
    let id = Uuid::parse_str(fixture()["estateID"].as_str().unwrap()).unwrap();
    let mut a = peer(id, Arc::new(FederationRelay::new()));
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "p14-fixture", LatticeAnchor::udc("004"),
        "p14-fixture", "p14-fixture-v1");
    frame.lineage_id = Some(Uuid::new_v4());
    frame.sensitivity = AdjectiveSensitivity::Normal;
    let source_id = a.coordinator.capture(&a.handle, frame, NOW).unwrap().id;
    seed_drawer_state(&a, &source_id, raw);
    a.coordinator.activate_fact_extractor(a.extractor.clone() as Arc<dyn FactExtractor>, "p14-fixture-recipe", &a.handle).unwrap();
    (a, source_id)
}

/// Whether the fact adapter publishes an accepted derivation for a source seeded to
/// `raw` before extraction. Read in `publish_attempt` and `publish_typed_attempt` (derivations/fact_adapter/publish.rs and publish_typed.rs), where
/// the guard eligibility is `adjective & 63 <= 16`.
fn published_at_state(raw: i64) -> Result<bool, String> {
    let text = fixture()["sourceText"].as_str().unwrap().to_owned();
    let (a, source_id) = captured_at_state(&text, raw);
    a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW).map_err(|e| format!("{e:?}"))?;
    accepted_derivation_for(&a, &source_id, "fact-extraction")
}

/// Whether the producer's derivation store holds an accepted result for `source_id`
/// under `task_id`. It reads the store by each result's own work key, so the answer is
/// the publication's and not the read gate of `accepted_fact_derivation` (derivations/fact_adapter/accepted_fact_derivation.rs).
fn accepted_derivation_for(peer: &Peer, source_id: &str, task_id: &str) -> Result<bool, String> {
    let derivations = DerivationStore::new(peer.storage.clone());
    for row in rows(peer, "derivation_results") {
        let Some(TypedValue::Blob(bytes)) = row.get("envelope") else { continue; };
        let result: DerivationResult = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if result.work_key.task_id == task_id && result.work_key.source_revision.source_id == source_id
            && derivations.accepted(&result.work_key).map_err(|e| e.to_string())?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// G9 control: a Cluster A source (raw 0) publishes an accepted fact derivation.
#[test]
fn g9_control_cluster_a_source_publishes() {
    assert_eq!(published_at_state(0), Ok(true), "control: a Cluster A source must publish its facts");
}

/// G9 through the coordinator's batch: admitted for A16. The batch's debt selection and the
/// fact-extraction source rule (`Drawer::is_fact_extraction_source`, LocusKit
/// fact_extraction_source.rs) refuse raws 4-15 before the adapter's guard runs, so this answer
/// is the source rule's and not the guard's. The adapter's typed A16 checks are not isolated
/// by any sweep: the store's source predicate refuses the same raws on every route, as
/// `derivations/fact_adapter_publish_state_sweep_tests.rs` documents.
#[test]
// slow: all 64 declared states need isolated producer estates to prove the exact publication set.
fn g9_fact_publication_admits_exactly_a16() {
    let outcomes = sweep_outcomes(published_at_state);
    assert_declared_set("G9 coordinator batch publication", &outcomes,
        &admitted_raws(&outcomes, |published| *published), &BTreeSet::from([0, 1, 2, 3, 16]));
}

/// Whether `accepted_fact_derivation` holds the producer's accepted derivation once the
/// source is seeded to `raw` after extraction, optionally tombstoned. Read in
/// derivations/fact_adapter/accepted_fact_derivation.rs, which returns `None` for a tombstone or `raw > 16`.
fn held_at_state(raw: i64, tombstoned: bool) -> Result<bool, String> {
    let (a, _b, source_id, _result_id, _policies) = produced();
    seed_drawer_state(&a, &source_id, raw);
    if tombstoned {
        a.storage.row_store().update("drawers",
            BTreeMap::from([("tombstonedAt".to_string(), TypedValue::Timestamp(NOW + 1))]),
            &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("drawers", "id"), TypedValue::Text(source_id.clone()))).unwrap();
    }
    Ok(a.coordinator.accepted_fact_derivation(&a.handle, &source_id).map_err(|e| format!("{e:?}"))?.is_some())
}

/// G10 control: a Cluster A drawer that is not tombstoned is held.
#[test]
fn g10_control_cluster_a_drawer_is_held() {
    assert_eq!(held_at_state(0, false), Ok(true), "control: an untombstoned Cluster A drawer must be held");
}

/// G10: a drawer is held exactly when its state is in A16 and it is not tombstoned.
#[test]
// slow: all 64 declared states need isolated peer estates to prove the exact held-drawer set.
fn g10_drawer_held_admits_exactly_a16() {
    let outcomes = sweep_outcomes(|raw| held_at_state(raw, false));
    assert_declared_set("G10 drawer-held", &outcomes,
        &admitted_raws(&outcomes, |held| *held), &BTreeSet::from([0, 1, 2, 3, 16]));
}

/// G10: a tombstoned drawer is never held, whatever its state raw.
#[test]
// slow: all 64 declared states need isolated peers to prove a tombstoned drawer is never retained as held.
fn g10_tombstoned_drawer_is_never_held() {
    let outcomes = sweep_outcomes(|raw| held_at_state(raw, true));
    assert_declared_set("G10 tombstoned drawer", &outcomes,
        &admitted_raws(&outcomes, |held| *held), &BTreeSet::new());
}

/// Whether a fact-qualification result for a source seeded to `raw` before the batch
/// is accepted, which is the row the qualification duty writes. The public route reaches
/// the commit only for sources the upstream fact-extraction source predicate admits (raws
/// 0-3 and 16), so this helper measures the composed path, not the isolated commit
/// predicate. The sibling commit-state sweeps cover fresh sources and the adjective
/// equality pin after a stored-state change.
fn qualification_accepted_at_state(raw: i64) -> Result<bool, String> {
    let (mut a, source_id) = captured_at_state("Hello there.", raw);
    a.coordinator.activate_fact_qualifier(Arc::new(NegativeQualifier), FactQualificationPolicy {
        mode: FactQualificationMode::Filter, profile_id: "p14-qualified-en-v1".into(), qualified_for_filtering: true,
        languages: vec!["en".into()], positive_threshold: 0.8, negative_threshold: 0.2 },
        Some("en".into()), &a.handle).map_err(|e| format!("{e:?}"))?;
    a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW).map_err(|e| format!("{e:?}"))?;
    accepted_derivation_for(&a, &source_id, "fact-qualification")
}

/// G11 control: a Cluster A source (raw 0) has its qualification result accepted.
#[test]
fn g11_control_cluster_a_qualification_is_accepted() {
    assert_eq!(qualification_accepted_at_state(0), Ok(true), "control: a Cluster A qualification must be accepted");
}

/// G11 through the public route: the qualification row is written exactly for A16 = Cluster A
/// plus superseded (16). The upstream source predicate screens ineligible raws before
/// commit, so this is publication-path coverage, not an isolated commit-guard proof.
#[test]
// slow: all 64 declared states need isolated peers to prove the exact synchronized fact-qualification set.
fn g11_fact_qualification_row_admits_exactly_a16() {
    let outcomes = sweep_outcomes(qualification_accepted_at_state);
    assert_declared_set("G11 fact qualification row", &outcomes,
        &admitted_raws(&outcomes, |accepted| *accepted), &BTreeSet::from([0, 1, 2, 3, 16]));
}
