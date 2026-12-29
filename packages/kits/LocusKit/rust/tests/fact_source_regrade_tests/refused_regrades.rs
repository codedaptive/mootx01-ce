// codechi:test rit
//! A refused correction or peer re-grade writes nothing.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::{CaptureFrame, MutationKind};
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;

use super::support::{MUTATE_NOW, NOW, OPEN, REGRADED, bits, file, fixture, record, regrade_events, row};

#[test]
fn a_correction_naming_the_held_value_on_a_withdrawn_drawer_is_refused() {
    let f = fixture();
    let id = f.estate.capture(CaptureFrame::new("Withdrawn note.", CaptureChannel::Typed, "regrade",
        LatticeAnchor::udc("004"), "test-agent", "test-v1"), NOW).unwrap().id;
    f.estate.withdraw(&id, None, NOW).unwrap();
    // A captured drawer holds normal sensitivity and verbatim trust.
    assert!(f.estate.mutate_at(&id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).is_err());
    assert!(f.estate.mutate_at(&id, MutationKind::CorrectTrust(Trust::Verbatim), None, MUTATE_NOW).is_err());
}

#[test]
fn a_refused_peer_regrade_leaves_nothing_written_on_both_paths() {
    for path in ["upsert_sync", "transaction"] {
        let f = fixture();
        // The source made public: its facts follow it (no field floored), so a
        // secret and public source would file them secret and public.
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
        file(&f, OPEN, bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap") & !63, 0);
        let before: BTreeMap<&str, _> = REGRADED.iter().chain([OPEN].iter())
            .map(|id| (*id, (row(&f.storage, "kg_facts", id), regrade_events(&f, id).len()))).collect();
        let drawer_before = row(&f.storage, "drawers", &f.source.id);
        let mut sent = record(&f.storage, "drawers", &f.source.id);
        // Secret (48) and public (32): I-22, which a fact may not carry.
        let mut adjective = bits(&drawer_before, "adjectiveBitmap");
        adjective = (adjective & !(63 << 6)) | (48 << 6);
        adjective = (adjective & !(63 << 12)) | (32 << 12);
        sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
        let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let outcome = if path == "upsert_sync" {
            seam.row_store().upsert_sync("drawers", sent.clone(), &["id".into()]).map(|_| ())
        } else {
            seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().upsert_sync("drawers", sent.clone(), &["id".into()]).map(|_| ())
            })
        };
        assert!(outcome.is_err(), "{path}: the re-grade refuses");
        assert_eq!(row(&f.storage, "drawers", &f.source.id), drawer_before, "{path}: the drawer is not written");
        for id in REGRADED.iter().chain([OPEN].iter()) {
            assert_eq!(row(&f.storage, "kg_facts", id), before[id].0, "{path} {id}");
            assert_eq!(regrade_events(&f, id).len(), before[id].1, "{path} {id}: no event");
        }
    }
}
