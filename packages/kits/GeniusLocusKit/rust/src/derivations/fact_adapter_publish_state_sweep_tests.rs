// codechi:test rit
//! Publish-guard state sweeps (spotlight-parse-defects-2, G9 typed and untyped sites).
//! Over 150 lines: the tests of the publish-guard state sweeps of the typed and untyped publish; the conversion splits a test file only past 300 lines.
//!
//! `FactDerivationAdapter::publish_typed_with_profile` and `FactDerivationAdapter::publish` carry typed
//! Cluster-A-or-superseded checks in their commit callbacks.
//! The publication also checks the source row against `fact_extraction_source_predicate`
//! (LocusKit fact_extraction_source.rs, used by `publish_extracted_facts_with_derivation`),
//! which admits exactly raws 0-3 and 16 for live drawers. That predicate refuses raws 4-15 on
//! every route these sweeps reach, so the sweeps measure the composed publication, and they do
//! not isolate the adapter's own check. The typed entry point is crate-private, so this file
//! drives it directly. The untyped entry point takes the drawer directly, so no debt selection
//! runs before it.
//!
//! Contract: A16 = Cluster A plus superseded = {0, 1, 2, 3, 16}.

use super::*;
use crate::derivations::{DerivationIdentity, DerivationStore, SourceByteRange};
use crate::EstateCoordinator;
use fact_extraction_kit::{FactExtractorKind, FactExtractorModelSpec};
use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials}, drawer_operational::CaptureChannel, frames::CaptureFrame,
    fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore}};
use locus_kit::{drawer::Drawer, kg_fact::KGFact};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The recipe the typed sweep publishes under. It is registered as an active model row
/// when the estate opens, before any publication, because the publication refuses an
/// unregistered recipe with `Ok(None)`.
const RECIPE: &str = "typed-publish-state-sweep";

/// The recipe the untyped sweep publishes under, registered the same way as `RECIPE`.
const UNTYPED_RECIPE: &str = "untyped-publish-state-sweep";

/// One SQLite estate a sweep publishes into, with `recipe` registered as an active model.
/// A sweep opens one estate and gives every state its own freshly captured source: the
/// publication reads only that source's row and writes only that source's derivation, so
/// each state's attempt stays independent of every other state's.
struct SweepEstate {
    dir: std::path::PathBuf,
    storage: Arc<dyn persistence_kit::Storage>,
    coordinator: EstateCoordinator,
    handle: crate::EstateHandle,
    spec: FactExtractorModelSpec,
}

impl SweepEstate {
    fn open(recipe: &str, schema_version: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("{recipe}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(dir.join("estate.sqlite").to_str().unwrap(), 1000, None, 5.0).unwrap());
        let storage = store.storage().unwrap();
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new(recipe), 0, 100).unwrap();
        crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
        let spec = FactExtractorModelSpec {
            provider_id: recipe.into(), model_id: recipe.into(),
            model_version: "1".into(), schema_version: schema_version.into(),
            extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 12_000, maximum_facts_per_source: 8,
        };
        // The publication looks up an active `fact_extractor_models` row for the recipe
        // (drawer_store_inmemory.rs, `registry.is_empty()`) and returns `Ok(None)` without
        // an error when there is none. The row is written directly, as
        // `sqlite_short_quote_attribution_persists_reopens_and_transfers_without_model` does
        // in fact_adapter_sqlite_tests/template_and_attribution_tests.rs.
        FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new(
            recipe.into(), spec.provider_id.clone(), spec.model_id.clone(),
            spec.model_version.clone(), spec.schema_version.clone(),
            "specializedModel".into(), 12_000, 8,
            true,
        ), true).unwrap();
        Self { dir, storage, coordinator, handle, spec }
    }

    /// Captures a new source, sets its stored state raw to `raw` (keeping the
    /// sensitivity tier), and returns the source as the estate now reads it.
    fn source_at_state(&self, raw: i64) -> Drawer {
        let estate = self.coordinator.estate_for(&self.handle).unwrap();
        // The source is filed through LocusKit's capture directly, not the coordinator's
        // verb: the verb adds the SSC-facts write and the wing-lexicon fold, which the
        // publication never reads, and in a debug build they cost about a second per
        // capture plus a one-time bundled FDC load of tens of seconds on the first.
        let captured = estate.capture(CaptureFrame::new("Hello there.", CaptureChannel::Typed, "fixture",
            LatticeAnchor::udc("004"), "test", "test"), 1000).unwrap();
        let adjective = (captured.adjective_bitmap & !63) | raw;
        self.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(captured.id.clone()))).unwrap();
        estate.get_drawer(&captured.id).unwrap().unwrap()
    }

    fn estate_id(&self) -> String { uuid::Uuid::from_bytes(self.handle.estate_uuid).to_string() }

    /// Publishes a new source at state `raw` as a typed result with no candidates.
    /// `Ok(Some(_))` is a publication; `Ok(None)` is the guard refusing it.
    fn publish_typed(&self, raw: i64) -> Result<Option<usize>, String> {
        let source = self.source_at_state(raw);
        // Full coverage of the source with no candidates: a complete-empty typed result.
        let progress = TypedFactProgress { covered_ranges: vec![SourceByteRange::new(0, source.content.len() as i64)], ..Default::default() };
        let derivations = DerivationStore::new(self.storage.clone());
        FactDerivationAdapter::publish_typed_with_profile(&self.estate_id(), &source, RECIPE, &self.spec,
            None, &[], &progress, self.coordinator.estate_for(&self.handle).unwrap(), &derivations, 1001, None, None)
    }

    /// Publishes a new source at state `raw` with one untyped fact that quotes the whole
    /// source. The p14 fixture published an empty fact slice and got `Ok(None)` for raw 0,
    /// so this fixture carries one fact. `Ok(Some(n))` is a publication of `n` facts;
    /// `Ok(None)` is the publication refusing the source.
    fn publish_untyped(&self, raw: i64) -> Result<Option<usize>, String> {
        let source = self.source_at_state(raw);
        let spec = &self.spec;
        // The fact quotes the whole source, so its evidence matches the snapshot text byte for byte.
        let mut fact = KGFact::new(uuid::Uuid::new_v4().to_string(), "greeting".into(), "says".into(), "hello".into(),
            source.id.clone(), 1000);
        fact.evidence_quote = source.content.clone();
        fact.evidence_start = 0;
        fact.evidence_end = source.content.chars().count() as i64;
        fact.evidence_start_utf8_byte = 0;
        fact.evidence_end_utf8_byte = source.content.len() as i64;
        fact.source_digest = DerivationIdentity::content_digest(&source.content);
        fact.extractor_provider_id = spec.provider_id.clone();
        fact.extractor_model_id = spec.model_id.clone();
        fact.extractor_model_version = spec.model_version.clone();
        fact.extraction_schema_version = spec.schema_version.clone();
        let derivations = DerivationStore::new(self.storage.clone());
        FactDerivationAdapter::publish(&self.estate_id(), &source, UNTYPED_RECIPE, spec,
            std::slice::from_ref(&fact), self.coordinator.estate_for(&self.handle).unwrap(), &derivations, 1001)
    }
}

impl Drop for SweepEstate {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); }
}

/// One typed publication on its own fresh estate.
fn typed_publish_at_state(raw: i64) -> Result<Option<usize>, String> {
    SweepEstate::open(RECIPE, "canonical-facts-v1").publish_typed(raw)
}

/// Control: a Cluster A source (raw 0) passes the typed publish guard.
#[test]
fn g9_control_typed_publish_guard_publishes_cluster_a() {
    assert_eq!(typed_publish_at_state(0), Ok(Some(0)),
        "control: a Cluster A source must publish its typed result through the guard");
}

/// G9 typed guard: the typed publication is admitted exactly for A16.
#[test]
// slow: 64 states, each one capture and one typed publication on a shared estate (about 8 s in a debug build on a loaded host).
fn g9_typed_publish_guard_admits_exactly_a16() {
    // Every declared state raw 0..64, each published from its own source in one shared estate.
    let estate = SweepEstate::open(RECIPE, "canonical-facts-v1");
    let outcomes: BTreeMap<i64, Result<Option<usize>, String>> = (0..64).map(|raw| (raw, estate.publish_typed(raw))).collect();
    let admitted: BTreeSet<i64> = outcomes.iter()
        .filter(|(_, outcome)| matches!(outcome, Ok(Some(_))))
        .map(|(raw, _)| *raw).collect();
    let expected = BTreeSet::from([0, 1, 2, 3, 16]);
    let extra: Vec<i64> = admitted.difference(&expected).copied().collect();
    let missing: Vec<i64> = expected.difference(&admitted).copied().collect();
    let disagreeing: Vec<String> = extra.iter().chain(missing.iter())
        .map(|raw| format!("{raw} -> {:?}", outcomes[raw])).collect();
    assert!(extra.is_empty() && missing.is_empty(),
        "G9 typed publish guard: observed raws disagree with the contract. \
         Admitted but not in contract: {extra:?}. In contract but not admitted: {missing:?}. \
         Outcomes of disagreeing raws: {disagreeing:?}.");
}

/// One untyped publication on its own fresh estate.
fn untyped_publish_at_state(raw: i64) -> Result<Option<usize>, String> {
    SweepEstate::open(UNTYPED_RECIPE, "fact-extraction-v1").publish_untyped(raw)
}

/// Control: a Cluster A source (raw 0) publishes its untyped fact through the guard.
#[test]
fn g9_untyped_control_cluster_a_source_publishes() {
    assert_eq!(untyped_publish_at_state(0), Ok(Some(1)),
        "control: a Cluster A source must publish its untyped fact through the guard");
}

/// G9 untyped guard: the untyped publication is admitted exactly for A16.
#[test]
// slow: 64 states, each one capture and one untyped publication on a shared estate (about 6 s in a debug build on a loaded host).
fn g9_untyped_publish_guard_admits_exactly_a16() {
    // Every declared state raw 0..64, each published from its own source in one shared estate.
    let estate = SweepEstate::open(UNTYPED_RECIPE, "fact-extraction-v1");
    let outcomes: BTreeMap<i64, Result<Option<usize>, String>> = (0..64).map(|raw| (raw, estate.publish_untyped(raw))).collect();
    let admitted: BTreeSet<i64> = outcomes.iter()
        .filter(|(_, outcome)| matches!(outcome, Ok(Some(_))))
        .map(|(raw, _)| *raw).collect();
    let expected = BTreeSet::from([0, 1, 2, 3, 16]);
    let extra: Vec<i64> = admitted.difference(&expected).copied().collect();
    let missing: Vec<i64> = expected.difference(&admitted).copied().collect();
    let disagreeing: Vec<String> = extra.iter().chain(missing.iter())
        .map(|raw| format!("{raw} -> {:?}", outcomes[raw])).collect();
    assert!(extra.is_empty() && missing.is_empty(),
        "G9 untyped publish guard: observed raws disagree with the contract. \
         Admitted but not in contract: {extra:?}. In contract but not admitted: {missing:?}. \
         Outcomes of disagreeing raws: {disagreeing:?}.");
}
