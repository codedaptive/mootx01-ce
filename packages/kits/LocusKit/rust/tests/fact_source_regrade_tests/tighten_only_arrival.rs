// codechi:test rit
//! An arrival only tightens, and receivers agree on the adjective triple.
//!
//! Tighten-only arrival and the receiver agreement

use locus_kit::adjectives::AdjectiveExportability;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;

use super::support::{ACTIVE, MUTATE_NOW, bits, fixture, fixture_named, record, row};

#[test]
fn arrival_only_tightens_a_private_fact_stays_private_under_a_held_public_source() {
    let f = fixture();
    // This device holds the source public; the peer made it private and filed
    // a private fact. The drawer, held here, re-grades the facts to private;
    // the arriving fact is already private.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
    let mut sent_drawer = record(&f.storage, "drawers", &f.source.id);
    let held = bits(&sent_drawer, "adjectiveBitmap");
    sent_drawer.insert("adjectiveBitmap".into(), TypedValue::Bitmap(held & !(63 << 12)));
    let id = "00000000-0000-4000-8000-00000000f009";
    let mut fact = record(&f.storage, "kg_facts", ACTIVE);
    fact.insert("id".into(), TypedValue::Text(id.into()));
    fact.insert("adjectiveBitmap".into(), TypedValue::Bitmap(held & !(63 << 12) & !63));
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    seam.row_store().insert_sync("kg_facts", fact).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") >> 12 & 63, 0, "the fact arrives private");
    seam.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().upsert_sync("drawers", sent_drawer.clone(), &["id".into()]).map(|_| ())
    }).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") >> 12 & 63, 0, "and stays private");
}

#[test]
fn arrival_only_tightens_a_fact_sent_secret_stays_secret_when_the_drawer_never_arrives() {
    let f = fixture();
    let id = "00000000-0000-4000-8000-00000000f00a";
    let mut fact = record(&f.storage, "kg_facts", ACTIVE);
    fact.insert("id".into(), TypedValue::Text(id.into()));
    let sent = (bits(&fact, "adjectiveBitmap") & !(63 << 6)) | (48 << 6);
    fact.insert("adjectiveBitmap".into(), TypedValue::Bitmap(sent));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", fact).unwrap();
    assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") >> 6 & 63, 48);
}

#[test]
fn the_receivers_adjective_agreement_is_the_held_triple_or_at_least_as_strict_as_the_artifact() {
    use locus_kit::fact_source_regrade::stored_access_agrees;
    let agrees = |stored: i64, artifact: i64, source: Option<i64>| stored_access_agrees(stored, artifact, source, None);
    let adjective = |sensitivity: i64, exportability: i64, trust: i64| (sensitivity << 6) | (exportability << 12) | (trust << 18) | 2;
    let artifact = adjective(16, 0, 0);
    let source = adjective(32, 0, 4);
    assert!(agrees(artifact, artifact, None));
    assert!(agrees(adjective(32, 0, 4), artifact, Some(source)), "the held source's whole triple");
    assert!(agrees(adjective(48, 0, 0), artifact, Some(source)), "stricter than the artifact");
    assert!(agrees(adjective(32, 0, 0), artifact, None), "stricter, no held source");
    assert!(!agrees(adjective(0, 0, 0), artifact, Some(source)), "laxer than the artifact");
    assert!(!agrees(adjective(32, 0, 5), artifact, Some(source)), "a trust that is neither side's");
    assert!(!agrees(artifact & !63, artifact, Some(source)), "a state that differs");
    assert!(!agrees(artifact | (1 << 40), artifact, Some(source)), "a high bit that differs");
    assert!(!agrees(adjective(0, 32, 0), adjective(0, 0, 0), Some(adjective(32, 32, 0))), "a lax mix");
    assert!(!agrees(adjective(48, 32, 0), adjective(48, 0, 0), Some(adjective(0, 32, 0))), "a lax mix, I-22");
    assert!(agrees(adjective(0, 0, 0), adjective(0, 32, 0), Some(adjective(0, 32, 0))), "private under public: stricter");
    // A stored sensitivity outside the four tiers names no tier: it agrees only as the artifact's own raw.
    assert!(!agrees(adjective(5, 0, 0), adjective(16, 0, 0), None), "raw 5 under elevated");
    assert!(!agrees(adjective(50, 0, 0), adjective(48, 0, 0), None), "raw 50 under secret");
    assert!(agrees(adjective(5, 0, 0), adjective(5, 0, 0), None), "the artifact's own raw");
    // A copy contested by a source re-grade (raw 2) agrees with an accepted
    // artifact (raw 3) when its access agrees; no other state change does.
    let with_state = |adjective: i64, state: i64| (adjective & !63) | state;
    let accepted_artifact = with_state(adjective(16, 0, 3), 3);
    assert!(agrees(with_state(adjective(32, 0, 4), 2), accepted_artifact, Some(adjective(32, 0, 4))), "a demoted copy");
    assert!(!agrees(with_state(adjective(0, 0, 3), 2), accepted_artifact, Some(adjective(32, 0, 4))), "a demoted copy laxer than the artifact");
    assert!(!agrees(with_state(adjective(16, 0, 3), 0), accepted_artifact, None), "active against an accepted artifact");
    assert!(!agrees(with_state(adjective(16, 0, 3), 2), with_state(adjective(16, 0, 3), 0), None), "contested against an active artifact");
}

#[test]
fn arrival_decodes_before_it_compares() {
    use locus_kit::fact_source_regrade::arrived;
    assert_eq!(arrived(32 << 12, 40 << 12) >> 12 & 63, 0, "held 40 decodes private");
    assert_eq!(arrived(48 << 6, 50 << 6) >> 6 & 63, 48, "held 50 ranks secret");
    assert_eq!(arrived((16 << 6) | (32 << 12) | (1 << 18) | 2, (32 << 6) | (4 << 18)), (32 << 6) | (4 << 18) | 2);
}

#[test]
fn a_drawer_arriving_after_its_facts_never_widens_them_on_both_paths() {
    for path in ["upsert_sync", "transaction"] {
        let a = fixture();
        // The fact record is taken while the source is private, as a fact the
        // peer sent before it made the source public.
        let fact = record(&a.storage, "kg_facts", ACTIVE);
        a.estate.mutate_at(&a.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
        let drawer = record(&a.storage, "drawers", &a.source.id);
        assert!(locus_kit::fact_source_regrade::is_public(bits(&drawer, "adjectiveBitmap")));
        let b = fixture_named("b");
        let seam = InboundSyncStorage::new(b.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let mut fact = fact.clone();
        fact.insert("id".into(), TypedValue::Text("00000000-0000-4000-8000-00000000e0aa".into()));
        seam.row_store().insert_sync("kg_facts", fact).unwrap();
        if path == "upsert_sync" {
            seam.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).unwrap();
        } else {
            seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().upsert_sync("drawers", drawer.clone(), &["id".into()]).map(|_| ())
            }).unwrap();
        }
        let stored = bits(&row(&b.storage, "kg_facts", "00000000-0000-4000-8000-00000000e0aa"), "adjectiveBitmap");
        assert!(!locus_kit::fact_source_regrade::is_public(stored), "{path}: the fact stays private");
    }
}
