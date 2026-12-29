// codechi:test rit
//! `DerivationStore` selection, discard and missing-pointer tests.
//! Over 150 lines: the tests of `DerivationStore` selection, discard and missing pointers; the conversion splits a test file only past 300 lines.

use std::collections::BTreeMap;
use std::sync::Arc;
use persistence_kit::{IsolationLevel, Storage, StorageError, TypedValue};
use locus_kit::drawer_store::DrawerStore as _;
use crate::derivations::*;
use super::helpers::equals;

/// An estate store (whose storage carries LocusKit's `kg_facts`) with the
/// derivation schema, and staged, part-carrying results for one work key.
struct Fixture { storage: Arc<dyn Storage>, store: DerivationStore, source: DerivationSourceSnapshot, work: WorkKey,
    policy: DerivationAcceptancePolicy, bytes: Vec<u8> }
impl Fixture {
    fn new() -> Self {
        let drawers = locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap();
        let storage = drawers.storage().unwrap();
        storage.open(&DerivationStore::schema_declaration()).unwrap();
        let text = "A recorded fact.";
        let revision = SourceRevision::new("test", "source", DerivationIdentity::content_digest(text), "content-kind:0");
        let work = WorkKey::new(revision.clone(), FactDerivationAdapter::TASK_ID, FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID,
            fact_extraction_kit::FactShapeCatalog::CATALOG_ID, FactDerivationAdapter::typed_target_policy_revision());
        let policy = DerivationAcceptancePolicy::new(&work.task_id, &work.semantic_recipe_id, &work.catalog_id,
            &work.target_policy_revision, BTreeMap::from([("strong".to_string(), 100), ("weak".to_string(), 1)]));
        Self { store: DerivationStore::new(storage.clone()), storage, source: DerivationSourceSnapshot::new(revision, text, true, true),
            work, policy, bytes: br#"{"facts":[{"id":"grounded"}]}"#.to_vec() }
    }
    fn staged(&self, quality: &str, created_at: i64) -> DerivationResult { self.staged_under(quality, created_at, "recipe") }
    fn staged_under(&self, quality: &str, created_at: i64, recipe: &str) -> DerivationResult { self.staged_as(quality, created_at, recipe, true) }
    fn staged_as(&self, quality: &str, created_at: i64, recipe: &str, complete: bool) -> DerivationResult {
        let shape = fact_extraction_kit::FactShapeCatalog::SHAPES[0].id.to_string();
        let reference = DerivationArtifactRef::new("canonical-facts-v1", "kg-canonical-facts.v1", 1,
            DerivationIdentity::raw_digest(&self.bytes), self.bytes.len() as i64, 1);
        let covered = if complete { BTreeMap::from([(shape.clone(), vec![SourceByteRange::new(0, self.source.text.len() as i64)])]) }
            else { BTreeMap::new() };
        let coverage = DerivationCoverage::new(vec![shape], covered, vec![], complete, None);
        let outcome = if complete { DerivationOutcome::CompleteWithResults } else { DerivationOutcome::Partial };
        let result = DerivationResult::new(self.work.clone(), "local", "model", recipe, quality,
            outcome, coverage, vec![reference.clone()], created_at).unwrap();
        self.store.stage(&result).unwrap();
        self.store.stage_part(&DerivationResultPart::new(&result.result_id, &reference.artifact_id, 0, self.bytes.clone())).unwrap();
        result
    }
    fn commit(&self, result: &DerivationResult) -> DerivationDisposition { self.commit_active(result, None) }
    /// Commits `result` through `commit_replacing_invalid`, naming `invalid`.
    fn commit_replacing(&self, result: &DerivationResult, invalid: &str) -> DerivationDisposition {
        let bytes = self.bytes.clone();
        let validate = move |_: &DerivationResult, artifacts: &BTreeMap<String, Vec<u8>>, _: &DerivationSourceSnapshot|
            Ok(artifacts.get("canonical-facts-v1") == Some(&bytes));
        let prepared = self.store.prepare(&result.result_id, Some(&self.source), &self.policy, Some(&validate)).unwrap().prepared.unwrap();
        let mut disposition = None;
        self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            disposition = Some(DerivationStore::commit_replacing_invalid(&prepared, &self.source, tx.row_store().as_ref(), invalid)
                .map_err(|e| StorageError::InvalidQuery { detail: format!("{e:?}") })?);
            Ok(())
        }).unwrap();
        disposition.unwrap()
    }
    /// Commits `result` with `active` as this device's active fact-extractor recipe.
    fn commit_active(&self, result: &DerivationResult, active: Option<&str>) -> DerivationDisposition {
        let bytes = self.bytes.clone();
        let validate = move |_: &DerivationResult, artifacts: &BTreeMap<String, Vec<u8>>, _: &DerivationSourceSnapshot|
            Ok(artifacts.get("canonical-facts-v1") == Some(&bytes));
        let policy = self.policy.clone().with_active_provider_recipe(active.map(str::to_owned));
        let prepared = self.store.prepare(&result.result_id, Some(&self.source), &policy, Some(&validate)).unwrap().prepared.unwrap();
        let mut disposition = None;
        self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            disposition = Some(DerivationStore::commit(&prepared, &self.source, tx.row_store().as_ref())
                .map_err(|e| StorageError::InvalidQuery { detail: format!("{e:?}") })?);
            Ok(())
        }).unwrap();
        disposition.unwrap()
    }
    fn pointers(&self) -> Vec<BTreeMap<String, TypedValue>> {
        self.storage.row_store().query("derivation_acceptance", None, &[], None, None).unwrap()
            .into_iter().map(|row| row.values.into_iter().collect()).collect()
    }
    fn rows(&self, table: &str, column: &str, id: &str) -> usize {
        self.storage.row_store().count(table, Some(&equals(table, column, id))).unwrap()
    }
}

/// `commit_replacing_invalid`: a result that
/// re-derives a work key replaces the accepted result it names whatever
/// the rank, where `commit` retains the higher-ranked pointer; naming a
/// result the pointer does not hold ranks as `commit` does.
#[test]
fn commit_replacing_invalid_skips_the_ranking_tiers() {
    let f = Fixture::new();
    let held = f.staged("strong", 1);
    assert_eq!(f.commit(&held), DerivationDisposition::Accepted);
    let weaker = f.staged("weak", 2);
    assert_eq!(f.commit(&weaker), DerivationDisposition::Retained, "a lower rank never replaces by `commit`");
    assert_eq!(f.commit_replacing(&weaker, "some-other-result"), DerivationDisposition::Retained);
    assert_eq!(f.commit_replacing(&weaker, &held.result_id), DerivationDisposition::Accepted);
    let pointer = f.pointers().pop().unwrap();
    assert_eq!(pointer.get("result_id"), Some(&TypedValue::Text(weaker.result_id.clone())));
    assert_eq!(pointer.get("quality_rank"), Some(&TypedValue::Int(1)));
}

/// Discarding keeps a result an acceptance or a filed fact names and
/// removes an unreferenced one with its parts.
#[test]
fn discard_keeps_referenced_results() {
    let f = Fixture::new();
    let accepted = f.staged("strong", 1);
    assert_eq!(f.commit(&accepted), DerivationDisposition::Accepted);
    assert!(!f.store.discard_unaccepted(&accepted.result_id).unwrap(), "an acceptance names it");
    assert_eq!(f.rows("derivation_results", "id", &accepted.result_id), 1);
    let filed = f.staged("weak", 2);
    f.storage.row_store().insert("kg_facts", BTreeMap::from([("id".to_string(), TypedValue::Text("fact".into())),
        ("derivation_result_id".to_string(), TypedValue::Text(filed.result_id.clone()))])).unwrap();
    assert!(!f.store.discard_unaccepted(&filed.result_id).unwrap(), "a filed fact names it");
    assert_eq!(f.rows("derivation_results", "id", &filed.result_id), 1);
    let loose = f.staged("weak", 3);
    assert!(f.store.discard_unaccepted(&loose.result_id).unwrap());
    assert_eq!(f.rows("derivation_results", "id", &loose.result_id), 0);
    assert_eq!(f.rows("derivation_result_parts", "result_id", &loose.result_id), 0);
}

/// Equal-rank complete results select the lower result identity, in either
/// arrival order, so every device converges on one result.
#[test]
fn equal_rank_complete_results_select_the_lower_identity() {
    for second_arrives_lower in [false, true] {
        let f = Fixture::new();
        let one = f.staged("strong", 1);
        let two = f.staged("strong", 2);
        let (lower, higher) = if one.result_id < two.result_id { (one, two) } else { (two, one) };
        let (first, second) = if second_arrives_lower { (&higher, &lower) } else { (&lower, &higher) };
        f.commit(first);
        f.commit(second);
        assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, lower.result_id,
            "the lower identity is selected (lower arriving {})", if second_arrives_lower { "second" } else { "first" });
    }
}

/// At equal rank the active recipe's result is selected, whichever result
/// identity is lower and whichever arrives first.
#[test]
fn equal_rank_active_recipe_wins() {
    for active in ["old", "new"] { for active_arrives_first in [false, true] {
        let f = Fixture::new();
        let old = f.staged_under("strong", 1, "old");
        let new = f.staged_under("strong", 2, "new");
        let (winner, loser) = if active == "new" { (&new, &old) } else { (&old, &new) };
        let (first, second) = if active_arrives_first { (winner, loser) } else { (loser, winner) };
        assert_eq!(f.commit_active(first, Some(active)), DerivationDisposition::Accepted);
        assert_eq!(f.commit_active(second, Some(active)),
            if active_arrives_first { DerivationDisposition::Retained } else { DerivationDisposition::Accepted });
        assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, winner.result_id,
            "active {active}, arriving first {active_arrives_first}, identity lower {}", winner.result_id < loser.result_id);
    }}
}

/// Completeness still wins over the active recipe at equal rank, in either
/// direction.
#[test]
fn completeness_beats_the_active_recipe() {
    for active_is_partial in [false, true] {
        let f = Fixture::new();
        let held = f.staged_as("strong", 1, if active_is_partial { "new" } else { "old" }, !active_is_partial);
        let challenger = f.staged_as("strong", 2, if active_is_partial { "old" } else { "new" }, active_is_partial);
        assert_eq!(f.commit_active(&held, Some("new")), DerivationDisposition::Accepted);
        assert_eq!(f.commit_active(&challenger, Some("new")),
            if active_is_partial { DerivationDisposition::Accepted } else { DerivationDisposition::Retained });
        let complete = if active_is_partial { &challenger } else { &held };
        assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, complete.result_id,
            "active is partial {active_is_partial}: the complete result is selected");
    }
}

/// A higher qualified rank still wins over the active recipe.
#[test]
fn higher_rank_beats_the_active_recipe() {
    for active_arrives_first in [false, true] {
        let f = Fixture::new();
        let ranked = f.staged_under("strong", 1, "old");
        let active = f.staged_under("weak", 2, "new");
        let (first, second) = if active_arrives_first { (&active, &ranked) } else { (&ranked, &active) };
        f.commit_active(first, Some("new"));
        f.commit_active(second, Some("new"));
        assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, ranked.result_id);
    }
}

/// Replaying the same recipe with the same content changes nothing,
/// whichever identity is lower: the pointer is not written.
#[test]
fn active_recipe_replay_is_a_no_op() {
    for lower_arrives_second in [false, true] {
        let f = Fixture::new();
        let one = f.staged_under("strong", 1, "new");
        let two = f.staged_under("strong", 2, "new");
        let (lower, higher) = if one.result_id < two.result_id { (one, two) } else { (two, one) };
        let (held, replay) = if lower_arrives_second { (&higher, &lower) } else { (&lower, &higher) };
        assert_eq!(f.commit_active(held, Some("new")), DerivationDisposition::Accepted);
        let pointer = f.pointers();
        assert_eq!(f.commit_active(replay, Some("new")), DerivationDisposition::Retained);
        assert_eq!(f.pointers(), pointer, "the acceptance pointer is not written");
        assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, held.result_id);
    }
}

/// An acceptance whose result row is gone selects nothing; the next result
/// replaces it.
#[test]
fn acceptance_pointing_at_a_missing_result_is_replaced() {
    let f = Fixture::new();
    let strong = f.staged("strong", 1);
    assert_eq!(f.commit(&strong), DerivationDisposition::Accepted);
    // The result's delete arrives (a peer discarded or retracted it).
    f.storage.row_store().delete("derivation_result_parts", &equals("derivation_result_parts", "result_id", &strong.result_id)).unwrap();
    f.storage.row_store().delete("derivation_results", &equals("derivation_results", "id", &strong.result_id)).unwrap();
    let weak = f.staged("weak", 2);
    assert_eq!(f.commit(&weak), DerivationDisposition::Accepted, "a lower rank replaces a pointer to nothing");
    assert_eq!(f.store.accepted(&f.work).unwrap().unwrap().result_id, weak.result_id);
}
