// The Estate source-write contract spans these verbs; keeping their timed
// entry points together makes the observer-time cases easy to audit.
use crate::source_transaction_now_fixture::{assert_now, Fixture};
use locus_kit::recall_trace_item::RecallTraceItem;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::MutationKind;

macro_rules! timed_write {
    ($name:ident, $fixture:ident, $write:expr) => {
        #[test]
        fn $name() {
            let $fixture = Fixture::new();
            let log = $fixture.record();
            $write;
            assert_now(&log, stringify!($name));
        }
    };
}

#[test]
fn mutate_at() {
    let mut failed = Vec::new();
    for (name, kind) in [
        ("state", MutationKind::Contest),
        ("provenance", MutationKind::Confirm),
        ("subject", MutationKind::SetSubject("subject".into())),
        ("sensitivity", MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated)),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let log = f.record();
            f.estate.mutate_at(&f.drawer.id, kind, None, 4_102_444_800_000).unwrap();
            assert_now(&log, name);
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

timed_write!(withdraw, f, f.estate.withdraw(&f.drawer.id, None, 4_102_444_800_000).unwrap());
timed_write!(reanchor_at, f, f.estate.reanchor_at(&f.drawer.id, Some("new room"), None, None, 4_102_444_800_000).unwrap());
timed_write!(reanchor_anchor_at, f, f.estate.reanchor_anchor_at(&f.drawer.id, LatticeAnchor::udc("700"), "human", "correction", 4_102_444_800_000).unwrap());
timed_write!(reanchor_anchor_if, f, f.estate.reanchor_anchor_if(&f.drawer.id, LatticeAnchor::udc("700"), "human", "correction", 4_102_444_800_000, &|_, _| Ok(true)).unwrap());
timed_write!(expunge, f, { f.estate.expunge(&f.drawer.id, "request", true, 4_102_444_800_000, true, AdjectiveSensitivity::Secret, false).unwrap(); });
timed_write!(mark_subject_refused, f, { f.estate.mark_subject_refused(&f.drawer.id, "pipeline", "refused", 4_102_444_800_000).unwrap(); });
timed_write!(append_encode_complete_marker, f, f.estate.append_encode_complete_marker(&f.drawer.id, 1, "session", 4_102_444_800_000).unwrap());
timed_write!(append_reindex_complete_marker, f, f.estate.append_reindex_complete_marker(1, "session", 4_102_444_800_000).unwrap());
timed_write!(append_dream_cycle_marker, f, f.estate.append_dream_cycle_marker("dreamStart", "session", 4_102_444_800_000).unwrap());

#[test]
fn publish_extracted_facts() {
    let f = Fixture::new();
    f.activate_recipe();
    let log = f.record();
    assert_eq!(f.estate.publish_extracted_facts(&f.drawer.id, "source content", "recipe", &[], 4_102_444_800_000).unwrap(), Some(0));
    assert_now(&log, "publish_extracted_facts");
}

macro_rules! fact_write {
    ($name:ident, $f:ident, $write:expr) => {
        #[test]
        fn $name() {
            let $f = Fixture::new();
            let mut fact = locus_kit::kg_fact::KGFact::new("fact".into(), "Maya".into(), "age".into(), "34".into(), $f.drawer.id.clone(), 1_700_000_001_000);
            fact.operational_bitmap = locus_kit::kg_fact::KGFact::PROVISIONAL_MASK;
            $f.estate.add_kg_fact(&fact).unwrap();
            let log = $f.record();
            $write;
            assert_now(&log, stringify!($name));
        }
    };
}
fact_write!(accept_kg_fact, f, f.estate.accept_kg_fact("fact", "reviewer", 4_102_444_800_000).unwrap());
fact_write!(withdraw_kg_fact, f, f.estate.withdraw_kg_fact("fact", "reviewer", None, 4_102_444_800_000).unwrap());

#[test]
fn consolidate_transactionally() {
    let f = Fixture::new();
    let (drawers, first, _) = f.consolidation_drawers();
    let ids: Vec<&str> = drawers.iter().map(|d| d.id.as_str()).collect();
    let log = f.record();
    f.estate.consolidate_transactionally(&first, &ids[..3], "alice", 4_102_444_800_000).unwrap();
    assert_now(&log, "consolidate_transactionally");
}

#[test]
fn fold_in_transactionally() {
    let f = Fixture::new();
    let (drawers, first, second) = f.consolidation_drawers();
    let ids: Vec<&str> = drawers.iter().map(|d| d.id.as_str()).collect();
    f.estate.consolidate_transactionally(&first, &ids[..3], "alice", 1_700_000_002_000).unwrap();
    let log = f.record();
    f.estate.fold_in_transactionally(&second, &first.id, &ids, "alice", 4_102_444_800_000).unwrap();
    assert_now(&log, "fold_in_transactionally");
}

timed_write!(set_ssc_facts_at, f, { assert_eq!(f.estate.set_ssc_facts_at(&f.drawer.id, Some("facts"), 4_102_444_800_000).unwrap(), 1); });
timed_write!(set_span_indexed_at, f, { assert_eq!(f.estate.set_span_indexed_at(&f.drawer.id, 4_102_444_800_000).unwrap(), 1); });
timed_write!(set_facts_extracted, f, { assert_eq!(f.estate.set_facts_extracted(&f.drawer.id, 4_102_444_800_000).unwrap(), 1); });
timed_write!(set_facts_extracted_if_content_matches, f, { assert_eq!(f.estate.set_facts_extracted_if_content_matches(&f.drawer.id, "source content", 4_102_444_800_000).unwrap(), 1); });
timed_write!(set_anomalous_flag, f, { assert_eq!(f.estate.set_anomalous_flag(&f.drawer.id, true, 4_102_444_800_000).unwrap(), 1); });

macro_rules! recipe_write {
    ($name:ident, $f:ident, $write:expr) => {
        #[test]
        fn $name() {
            let $f = Fixture::new();
            $f.activate_recipe();
            let log = $f.record();
            assert_eq!($write, Some(1));
            assert_now(&log, stringify!($name));
        }
    };
}
recipe_write!(mark_fact_extraction_rejected_at, f, f.estate.mark_fact_extraction_rejected_at(&f.drawer.id, "source content", "recipe", 4_102_444_800_000).unwrap());
recipe_write!(mark_fact_extraction_settled_at, f, f.estate.mark_fact_extraction_settled_at(&f.drawer.id, "source content", "recipe", 4_102_444_800_000).unwrap());

#[test]
fn insert_recall_traces_at() {
    let mut failed = Vec::new();
    for name in ["nonempty", "empty"] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let log = f.record();
            let items = if name == "nonempty" { vec![RecallTraceItem::new("trace", &f.drawer.id, "2026-10-05T17:22:00Z", None, 0)] } else { vec![] };
            f.estate.insert_recall_traces_at(&items, 4_102_444_800_000).unwrap();
            if name == "nonempty" { assert_now(&log, name); }
            else {
                assert!(log.observed.lock().unwrap().is_empty(), "{name}: unexpected observe");
                assert!(log.finished.lock().unwrap().is_empty(), "{name}: unexpected finish");
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn patch_dataset_handle_content() {
    let f = Fixture::new();
    let handle = f.estate.capture_dataset_handle(uuid::Uuid::new_v4(), vec![], 0, "source", Some("wing"), "room", "alice", 0, "5", 1_700_000_001_000).unwrap();
    let log = f.record();
    f.estate.patch_dataset_handle_content(&handle.id, "changed", 4_102_444_800_000).unwrap();
    assert!(!log.observed.lock().unwrap().is_empty(), "content: no observe");
    assert_now(&log, "patch_dataset_handle_content");
}

#[test]
fn patch_dataset_handle_signatures_at() {
    let f = Fixture::new();
    let handle = f.estate.capture_dataset_handle(uuid::Uuid::new_v4(), vec![], 0, "source", Some("wing"), "room", "alice", 0, "5", 1_700_000_001_000).unwrap();
    let log = f.record();
    f.estate.patch_dataset_handle_signatures_at(&handle.id, "abc", std::collections::HashMap::new(), 4_102_444_800_000).unwrap();
    assert!(!log.observed.lock().unwrap().is_empty(), "signatures: no observe");
    assert_now(&log, "patch_dataset_handle_signatures_at");
}
