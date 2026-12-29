// codechi:test rit
//! The inbound seam refuses malformed drawer and kg_facts rows and writes nothing.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;

use super::support::{ACTIVE, MUTATE_NOW, OTHER_FACT, bits, events, fixture, record, regrade_events, row};

#[test]
fn a_kg_facts_row_whose_id_or_source_is_not_text_is_refused_naming_the_column() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let base = record(&f.storage, "kg_facts", ACTIVE);
    for column in ["id", "sourceDrawerID"] {
        let mut sent = base.clone();
        sent.insert("id".into(), TypedValue::Text("00000000-0000-4000-8000-00000000f0aa".into()));
        sent.insert(column.into(), TypedValue::Int(424_242));
        let before = f.storage.row_store().count("kg_facts", None).unwrap();
        match InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", sent) {
            Err(StorageError::TypeMismatch { column: named, .. }) => assert_eq!(named, column),
            other => panic!("{column}: expected a type mismatch, got {other:?}"),
        }
        assert_eq!(f.storage.row_store().count("kg_facts", None).unwrap(), before, "{column}: nothing written");
    }
}

#[test]
fn a_governed_column_sent_under_another_letter_case_is_refused_and_nothing_is_written() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let fact = record(&f.storage, "kg_facts", ACTIVE);
    let drawer = record(&f.storage, "drawers", &f.source.id);
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    // Each variant carries a value that would change what is stored, so an
    // admitted row would show: a new fact id, a lowered sensitivity, other
    // content or operational bits.
    let lowered = TypedValue::Bitmap(bits(&drawer, "adjectiveBitmap") & !(63 << 6));
    for (table, exact, variant, value) in [
        ("kg_facts", "sourceDrawerID", "SourceDrawerID", fact["sourceDrawerID"].clone()),
        ("kg_facts", "id", "ID", TypedValue::Text("00000000-0000-4000-8000-00000000f0ac".into())),
        ("drawers", "adjectiveBitmap", "AdjectiveBitmap", lowered),
        ("drawers", "operationalBitmap", "OperationalBitmap", TypedValue::Bitmap(1 << 40)),
        ("drawers", "content", "Content", TypedValue::Text("other content".into())),
    ] {
        let mut sent = if table == "kg_facts" { fact.clone() } else { drawer.clone() };
        if table == "kg_facts" && exact != "id" {
            sent.insert("id".into(), TypedValue::Text("00000000-0000-4000-8000-00000000f0ab".into()));
        }
        sent.remove(exact);
        sent.insert(variant.into(), value);
        let fact_rows = f.storage.row_store().count("kg_facts", None).unwrap();
        let drawer_row = row(&f.storage, "drawers", &f.source.id);
        match seam.row_store().upsert_sync(table, sent, &["id".into()]) {
            Err(StorageError::ConstraintViolation { detail }) => assert!(detail.contains(exact), "{variant}: names the column"),
            other => panic!("{variant}: expected a refusal, got {other:?}"),
        }
        assert_eq!(f.storage.row_store().count("kg_facts", None).unwrap(), fact_rows, "{variant}: nothing written");
        assert_eq!(row(&f.storage, "drawers", &f.source.id), drawer_row, "{variant}: drawer unchanged");
    }
}

#[test]
fn an_unreadable_adjective_bitmap_is_refused_on_drawers_and_kg_facts_naming_no_value() {
    let f = fixture();
    let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
    for (table, id) in [("drawers", f.source.id.as_str()), ("kg_facts", ACTIVE)] {
        let mut values = record(&f.storage, table, id);
        values.insert("adjectiveBitmap".into(), TypedValue::Text("3072-peer-value".into()));
        let error = seam.row_store().upsert_sync(table, values, &["id".into()]).expect_err(table);
        assert!(!format!("{error:?} {error}").contains("3072-peer-value"), "{table}: the error names no value");
    }
}

#[test]
fn a_drawer_or_fact_with_a_sensitivity_that_is_not_a_tier_is_refused_naming_no_value_and_nothing_is_written() {
    // Raws 8 and 17 sit between normal (0), elevated (16) and restricted (32);
    // 50 is above secret (48).
    for raw in [8i64, 17, 50] {
        for path in ["insert_sync", "upsert_sync", "transaction"] {
            let f = fixture();
            let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
            // A held drawer and a held fact (the write would update them), and
            // a new drawer and a new fact (the write would insert them).
            let new_drawer = "00000000-0000-4000-8000-00000000d0aa";
            let new_fact = "00000000-0000-4000-8000-00000000f0aa";
            let other_id = row(&f.storage, "kg_facts", OTHER_FACT).get("sourceDrawerID").cloned();
            let Some(TypedValue::Text(other_id)) = other_id else { panic!("other drawer id") };
            let mut drawer = record(&f.storage, "drawers", &other_id);
            drawer.insert("id".into(), TypedValue::Text(new_drawer.into()));
            let mut fact = record(&f.storage, "kg_facts", ACTIVE);
            fact.insert("id".into(), TypedValue::Text(new_fact.into()));
            let mut cases = vec![("drawers", new_drawer.to_string(), drawer), ("kg_facts", new_fact.to_string(), fact)];
            if path != "insert_sync" {
                cases.push(("drawers", f.source.id.clone(), record(&f.storage, "drawers", &f.source.id)));
                cases.push(("kg_facts", ACTIVE.to_string(), record(&f.storage, "kg_facts", ACTIVE)));
            }
            for (table, id, mut sent) in cases {
                let adjective = (bits(&sent, "adjectiveBitmap") & !(63 << 6)) | (raw << 6);
                sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
                let held = f.storage.row_store()
                    .query(table, Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.clone()))), &[], Some(1), None)
                    .unwrap().into_iter().next().map(|r| r.values);
                let audit_before = events(&f, &id).len();
                let fact_events_before = regrade_events(&f, ACTIVE).len();
                let outcome = match path {
                    "insert_sync" => seam.row_store().insert_sync(table, sent.clone()).map(|_| ()),
                    "upsert_sync" => seam.row_store().upsert_sync(table, sent.clone(), &["id".into()]).map(|_| ()),
                    _ => seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                        txn.row_store().upsert_sync(table, sent.clone(), &["id".into()]).map(|_| ())
                    }),
                };
                match outcome {
                    Err(StorageError::ConstraintViolation { detail }) => {
                        assert!(detail.contains("adjectiveBitmap") && detail.contains("sensitivity"), "the error names the field");
                        assert!(!detail.contains(&raw.to_string()) && !detail.contains(&adjective.to_string()), "the error names no value");
                    }
                    other => panic!("{raw} {path} {table} {id}: expected a constraint violation, got {other:?}"),
                }
                let after = f.storage.row_store()
                    .query(table, Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.clone()))), &[], Some(1), None)
                    .unwrap().into_iter().next().map(|r| r.values);
                assert_eq!(after, held, "{raw} {path} {table} {id}: nothing written");
                assert_eq!(events(&f, &id).len(), audit_before, "{raw} {path} {table} {id}: no event");
                assert_eq!(regrade_events(&f, ACTIVE).len(), fact_events_before, "{raw} {path}: no re-grade");
            }
        }
    }
}
