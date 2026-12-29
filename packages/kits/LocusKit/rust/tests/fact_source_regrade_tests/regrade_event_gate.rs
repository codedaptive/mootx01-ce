// codechi:test rit
//! The re-grade event is admitted through the gate, and the gate refuses what it cannot admit.
//!
//! The re-grade event: verb, id and refusal

use std::collections::{BTreeMap, HashSet};

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::frames::MutationKind;
use persistence_kit::*;
use uuid::Uuid;

use super::support::{
    ACTIVE, MUTATE_NOW, NOW, REGRADED, VECTOR_ESTATE, events, fact_triple, fixture, regrade_events, row,
    source_anchor,
};

/// A source mutate records each fact's re-grade event under the verb `Mutate`
/// and the registered name `regradeFromSource`. The event id is the content id
/// of the event's own wire fields, so the test recomputes that id from the
/// stored event.
#[test]
fn regrade_event_is_admitted_through_the_gate_on_mutate() {
    let f = fixture();
    let before: BTreeMap<&str, _> = REGRADED.iter().map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let anchor = source_anchor(&row(&f.storage, "drawers", &f.source.id));
    let mut stamps = HashSet::new();
    for id in REGRADED {
        let regrade = regrade_events(&f, id);
        assert_eq!(regrade.len(), 1, "{id}: one regrade event");
        let event = &regrade[0];
        assert_eq!(event.verb, "regradeFromSource", "{id}: the registered name");
        assert_eq!(event.row_id.0, row_key_derivation::deterministic_row_key(id).as_u128(), "{id}: the fact's row key");
        assert_eq!(event.before_bitmaps, Some(fact_triple(&before[id])), "{id}: before is the stored row before the write");
        assert_eq!(event.after_bitmaps, fact_triple(&row(&f.storage, "kg_facts", id)), "{id}: after is the stored row after the write");
        assert_eq!(event.after_lattice_anchor, anchor, "{id}: the source's anchor");
        let recomputed = substrate_lib::audit_gate::content_id(event.estate_uuid, event.row_id, &event.hlc, "regradeFromSource",
            event.after_bitmaps, anchor);
        assert_eq!(event.event_id, recomputed, "{id}: the id is the content id of the event's own fields");
        stamps.insert((event.hlc.physical_time, event.hlc.logical_count, event.hlc.node_id));
    }
    assert_eq!(stamps.len(), REGRADED.len(), "each event has its own HLC");
}

/// The merge seam hands back secret sensitivity with public exportability, the
/// pair I-22 forbids. No production merge produces it from an admitted source
/// (`stricter` and `without_i22` keep I-22), so the test injects it to exercise
/// the refusal.
fn secret_and_public(prior: i64, _source: i64) -> i64 {
    (prior & !((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12)
}

/// A re-grade that would write secret with public exportability is refused with
/// the re-grade's refusal prefix, and the transaction writes nothing: no fact
/// row changes and no event of any verb is recorded.
#[test]
fn regrade_forbidden_combination_is_refused_by_the_gate() {
    use locus_kit::fact_source_regrade::apply;
    let f = fixture();
    let estate = Uuid::parse_str(VECTOR_ESTATE).unwrap();
    let before: BTreeMap<&str, _> = REGRADED.iter().map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
    let refused = f.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        apply(&f.source.id, None, txn.row_store().as_ref(), txn.audit_log().as_ref(), estate, "test", secret_and_public,
            false, &mut || Ok(substrate_types::hlc::HLC::new(NOW, 1, 7)))?;
        Ok(())
    });
    match refused {
        Err(StorageError::ConstraintViolation { detail }) => {
            assert!(detail.starts_with(&format!("fact re-grade rejected for {ACTIVE}:")), "{detail}");
        }
        other => panic!("expected the re-grade refusal, got {other:?}"),
    }
    for id in REGRADED {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{id}: the refused transaction wrote nothing");
        assert!(events(&f, id).is_empty(), "{id}: no event");
    }
}

/// An injected merge with trust raw 9 is corrupt input: the audit vocabulary
/// admits only 0 through 6. The gate refuses it before any fact row or event
/// is written; valid source merges never produce this raw.
#[test]
fn regrade_off_scale_access_raw_is_refused_by_the_gate() {
    use locus_kit::fact_source_regrade::apply;
    let f = fixture();
    let estate = Uuid::parse_str(VECTOR_ESTATE).unwrap();
    let before: BTreeMap<&str, _> = REGRADED.iter().map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
    let refused = f.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        apply(&f.source.id, None, txn.row_store().as_ref(), txn.audit_log().as_ref(), estate, "test",
            |prior, _source| (prior & !(63 << 18)) | (9 << 18), false,
            &mut || Ok(substrate_types::hlc::HLC::new(NOW, 1, 7)))?;
        Ok(())
    });
    match refused {
        Err(StorageError::ConstraintViolation { detail }) => {
            assert!(detail.starts_with(&format!("fact re-grade rejected for {ACTIVE}:")), "{detail}");
        }
        other => panic!("expected the re-grade refusal, got {other:?}"),
    }
    for id in REGRADED {
        assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{id}: the refused transaction wrote nothing");
        assert!(events(&f, id).is_empty(), "{id}: no event");
    }
}
