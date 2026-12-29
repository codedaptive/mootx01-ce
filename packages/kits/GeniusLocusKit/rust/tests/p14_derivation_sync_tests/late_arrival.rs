// codechi:test rit
// Facts that arrive before their result stay hidden, and a late result cannot
// be accepted for a rewritten, sensitive or deleted source.

use genius_locus_kit::derivations::DerivationDisposition;
use locus_kit::{drawer_store::DrawerStore, kg_fact::KGFact};
use persistence_kit::TypedValue;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

#[test]
fn fact_first_arrival_is_hidden_and_legacy_manual_fact_is_unchanged() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send(&mut a, &mut b, "drawers", &mut sequence);
    send(&mut a, &mut b, "nodes", &mut sequence);
    let mut manual = KGFact::new(Uuid::new_v4().to_string(), "Jack".into(),
        "birthday-note".into(), "human-confirmed".into(), source_id.clone(), NOW);
    manual.added_by = "human".into();
    b.store.add_kg_fact(&manual).unwrap();
    let mut legacy = KGFact::new(Uuid::new_v4().to_string(), "Jack".into(),
        "legacy-note".into(), "unbound legacy fact".into(), source_id.clone(), NOW);
    legacy.added_by = "fact-extraction:legacy".into();
    b.store.add_kg_fact(&legacy).unwrap();
    let legacy_row = rows(&b, "kg_facts").into_iter().find(|row|
        row.get("id") == Some(&TypedValue::Text(legacy.id.clone()))).unwrap();
    assert!(matches!(legacy_row.get("derivation_result_id"), None | Some(TypedValue::Null)));
    let producer_facts = rows(&a, "kg_facts");
    assert_eq!(producer_facts.len(), 1);
    assert_eq!(producer_facts[0].get("derivation_result_id"), Some(&TypedValue::Text(result_id.clone())),
        "the producer atomically marks machine facts before transport");
    send(&mut a, &mut b, "kg_facts", &mut sequence);
    assert!(visible(&b, &source_id).is_empty());
    assert!(b.store.all_kg_facts().unwrap().iter().any(|f| f.id == manual.id));
    assert!(b.store.all_kg_facts().unwrap().iter().any(|f| f.id == legacy.id));
    send(&mut a, &mut b, "fact_derivation_bindings", &mut sequence);
    send(&mut a, &mut b, "kg_fact_canonical_values", &mut sequence);
    send(&mut a, &mut b, "derivation_results", &mut sequence);
    send(&mut a, &mut b, "derivation_result_parts", &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    assert_eq!(visible(&b, &source_id).len(), 1);
    assert!(b.store.all_kg_facts().unwrap().iter().any(|f| f.id == manual.id));
    assert!(b.store.all_kg_facts().unwrap().iter().any(|f| f.id == legacy.id));
}

#[test]
// slow: produced() captures through the coordinator, whose SSC facts write reaches eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn rewritten_sensitive_or_deleted_source_cannot_accept_a_late_result() {
    for case in ["rewrite", "sensitive", "deleted"] {
        let (mut a, mut b, source_id, result_id, policies) = produced();
        let mut sequence = 0;
        send(&mut a, &mut b, "drawers", &mut sequence);
        send(&mut a, &mut b, "nodes", &mut sequence);
        let mut source = rows(&b, "drawers").into_iter().find(|row|
            row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
        match case {
            "rewrite" => { source.values.insert("content".into(), TypedValue::Text("Jack's birthday is July 1.".into())); }
            "sensitive" => {
                let prior = match source.get("adjectiveBitmap") {
                    Some(TypedValue::Bitmap(n) | TypedValue::Int(n)) => *n,
                    other => panic!("missing adjective bitmap: {other:?}"),
                };
                source.values.insert("adjectiveBitmap".into(), TypedValue::Bitmap((prior & !(63 << 6)) | (32 << 6)));
            }
            "deleted" => { source.values.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW + 1)); }
            _ => unreachable!(),
        }
        b.storage.row_store().upsert("drawers", source.values, &["id".into()]).unwrap();
        for table in ["derivation_results", "derivation_result_parts", "kg_facts",
            "fact_derivation_bindings", "kg_fact_canonical_values"] {
            send(&mut a, &mut b, table, &mut sequence);
        }
        let disposition = b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap();
        assert_eq!(disposition, if case == "rewrite" { DerivationDisposition::Stale }
            else { DerivationDisposition::Refused }, "{case}");
        assert!(rows(&b, "derivation_acceptance").is_empty());
        assert!(visible(&b, &source_id).is_empty(), "{case}");
    }
}
