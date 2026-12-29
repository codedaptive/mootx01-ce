// codechi:test rit
//! Commit-gate state sweep (spotlight-parse-defects-2, G11 commit site).
//!
//! The crate-private `publish_negative` entry drives fresh-source publication and
//! publication after a stored-state change. Fresh sources must satisfy the public
//! fact-source predicate. Held snapshots must also match the stored adjective,
//! so any change after inference is stale even when both states are eligible.
//! Prepare screens ineligible sources before commit; the fresh-source sweep
//! therefore measures the composed path, not the isolated commit predicate.
//!
//! Contract: A16 = Cluster A plus superseded = {0, 1, 2, 3, 16}.

use super::*;
use crate::EstateCoordinator;
use fact_extraction_kit::{FactExtractionError, FactQualificationMode, FactQualificationRequest, FactQualificationResult};
use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials}, drawer_operational::CaptureChannel, frames::CaptureFrame};
use std::collections::BTreeSet;

/// The qualifier is never asked to decide: `publish_negative` receives an already
/// computed negative and reads only the qualifier's identity.
struct NoQualify;
impl FactQualifier for NoQualify {
    fn package_id(&self) -> &str { "commit-state-sweep-package" }
    fn provider_recipe_id(&self) -> &str { "commit-state-sweep-recipe" }
    fn task_recipe_id(&self) -> &str { "commit-state-sweep-task" }
    fn qualify(&self, _: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        panic!("the commit-state sweep receives an already computed decision")
    }
}

/// One SQLite estate a sweep publishes into. A sweep opens one estate and gives
/// every state its own freshly captured source: the gate reads only that source's
/// row and writes only that source's qualification row, so each state's attempt
/// stays independent of every other state's.
struct SweepEstate {
    dir: std::path::PathBuf,
    storage: Arc<dyn persistence_kit::Storage>,
    coordinator: EstateCoordinator,
    handle: crate::EstateHandle,
}

impl SweepEstate {
    fn open() -> Self {
        let dir = std::env::temp_dir().join(format!("commit-state-sweep-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Arc::new(SqliteDrawerStore::from_path(dir.join("estate.sqlite").to_str().unwrap(), 1000, None, 5.0).unwrap());
        let storage = store.storage().unwrap();
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("commit-state-sweep"), 0, 100).unwrap();
        crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
        Self { dir, storage, coordinator, handle }
    }

    /// Captures a new source, sets its stored state raw to `raw` (keeping the
    /// sensitivity tier), and publishes the whole-source negative through the
    /// commit. `Accepted` means the gate matched and the qualification row was
    /// written; `Stale` means the gate refused the commit.
    fn publish(&mut self, raw: i64, fresh: bool, provenance_changed: bool) -> Result<DerivationDisposition, String> {
        // The source is filed through LocusKit's capture directly, not the coordinator's
        // verb: the verb adds the SSC-facts write and the wing-lexicon fold, which the gate
        // never reads, and in a debug build they cost about a second per capture plus a
        // one-time bundled FDC load of tens of seconds on the first (measured 28 s).
        let mut source = self.coordinator.estate_for(&self.handle).unwrap().capture(CaptureFrame::new(
            "First chunk. Birthday in second chunk.", CaptureChannel::Typed, "fixture", LatticeAnchor::udc("004"),
            "test", "test"), 1000).unwrap();
        // Fresh reads carry the seeded state. A held inference snapshot keeps its
        // captured state, so the adjective equality pin must refuse any change.
        let adjective = (source.adjective_bitmap & !63) | raw;
        self.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), V::Bitmap(adjective))]),
            &P::Eq(Column::new("drawers", "id"), V::Text(source.id.clone()))).unwrap();
        if fresh { source.adjective_bitmap = adjective; }
        let estate_id = uuid::Uuid::from_bytes(self.handle.estate_uuid).to_string();
        let policy = FactQualificationPolicy { mode: FactQualificationMode::Filter, profile_id: "commit-state-sweep".into(),
            qualified_for_filtering: true, languages: vec!["en".into()], positive_threshold: 0.8, negative_threshold: 0.2 };
        if provenance_changed {
            // Change only provenance after inference; every other captured field remains fixed.
            self.storage.row_store().update("drawers", BTreeMap::from([("provenance".to_string(), V::Bitmap(source.provenance ^ 1))]),
                &P::Eq(Column::new("drawers", "id"), V::Text(source.id.clone()))).unwrap();
        }
        FactQualificationDerivation::publish_negative(&estate_id, &source, &NoQualify, &policy, Some("en"), self.storage.clone(), 1001)
    }
}

impl Drop for SweepEstate {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); }
}

/// One attempt on its own fresh estate.
fn publish_at_state(raw: i64, fresh: bool) -> Result<DerivationDisposition, String> {
    publish_at_state_with_provenance(raw, fresh, false)
}

fn publish_at_state_with_provenance(raw: i64, fresh: bool, provenance_changed: bool) -> Result<DerivationDisposition, String> {
    SweepEstate::open().publish(raw, fresh, provenance_changed)
}

/// Every declared state raw 0..64, each published from its own source in one shared estate.
fn publish_every_state(fresh: bool) -> BTreeMap<i64, Result<DerivationDisposition, String>> {
    let mut estate = SweepEstate::open();
    (0..64).map(|raw| (raw, estate.publish(raw, fresh, false))).collect()
}

/// Control: a Cluster A source (raw 0) passes the commit gate, so the qualification row is written.
#[test]
fn g11_control_commit_gate_commits_cluster_a() {
    assert_eq!(publish_at_state(0, true), Ok(DerivationDisposition::Accepted),
        "control: a Cluster A source must pass the qualification commit gate");
}

/// G11 fresh-source publication: prepare and commit together admit exactly A16.
#[test]
// slow: 64 states, each one capture and one commit on a shared estate (about 10 s in a debug build on a loaded host).
fn g11_commit_gate_admits_exactly_a16() {
    let outcomes = publish_every_state(true);
    let admitted: BTreeSet<i64> = outcomes.iter()
        .filter(|(_, outcome)| matches!(outcome, Ok(DerivationDisposition::Accepted)))
        .map(|(raw, _)| *raw).collect();
    let expected = BTreeSet::from([0, 1, 2, 3, 16]);
    let extra: Vec<i64> = admitted.difference(&expected).copied().collect();
    let missing: Vec<i64> = expected.difference(&admitted).copied().collect();
    let disagreeing: Vec<String> = extra.iter().chain(missing.iter())
        .map(|raw| format!("{raw} -> {:?}", outcomes[raw])).collect();
    assert!(extra.is_empty() && missing.is_empty(),
        "G11 qualification commit gate: observed raws disagree with the contract. \
         Admitted but not in contract: {extra:?}. In contract but not admitted: {missing:?}. \
         Outcomes of disagreeing raws: {disagreeing:?}.");
}

/// A snapshot captured active can commit only while its stored adjective agrees.
#[test]
// slow: 64 states, each one capture and one commit on a shared estate (about 10 s in a debug build on a loaded host).
fn g11_adjective_pin_refuses_every_changed_state() {
    let outcomes = publish_every_state(false);
    let admitted: BTreeSet<i64> = outcomes.iter()
        .filter(|(_, outcome)| matches!(outcome, Ok(DerivationDisposition::Accepted)))
        .map(|(raw, _)| *raw).collect();
    assert_eq!(admitted, BTreeSet::from([0]),
        "only the unchanged captured adjective may commit: {outcomes:?}");
}

/// A provenance-only race must invalidate the captured inference snapshot.
#[test]
fn g11_provenance_only_change_is_stale() {
    assert_eq!(publish_at_state_with_provenance(0, false, true), Ok(DerivationDisposition::Stale));
}
