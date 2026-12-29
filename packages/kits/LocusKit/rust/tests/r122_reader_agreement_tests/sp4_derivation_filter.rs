// codechi:test rit
//! Liveness: the derivation filter's source guard admits Cluster A and Superseded sources only.

use std::collections::BTreeMap;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use locus_kit::fact_derivation_binding::FactDerivationPublicationContext;
use locus_kit::fact_derivation_binding::FactDerivationSourceGuard;
use persistence_kit::*;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::schema::TableDeclaration;

use super::support::*;

// --- Derivation filter's source guard ----------------------------------------

/// The `derivation_acceptance` pointer the derivation filter reads. `src/` does not
/// declare this table, so the fixture declares the three columns the filter reads.
fn sp4_derivation_acceptance_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "Sp4DerivationAcceptanceFixture",
        1,
        vec![TableDeclaration::new(
            "derivation_acceptance",
            vec![
                ColumnDeclaration::text("work_key_digest"),
                ColumnDeclaration::text("result_id"),
                ColumnDeclaration::text("source_revision_digest"),
            ],
            vec!["work_key_digest".into()],
        )],
    )
}

/// The derivation filter's source guard. A fact is visible only when its
/// source drawer passes the guard, which admits Cluster A and raw 16 (the same set
/// as the extraction source). A source drawer in any other state must be skipped.
#[test]
fn sp4_v6_derivation_filter_admits_cluster_a_and_superseded_sources_only() {
    let (store, estate, storage) = in_memory_estate("sp4-v6");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("derivation binding schema");
    storage.open(&sp4_derivation_acceptance_schema()).expect("derivation acceptance fixture schema");
    let mut seeded = BTreeMap::new();
    let mut facts = Vec::new();
    for raw in RAW_RANGE {
        let content = format!("sp4 v6 source raw {raw}");
        let source = sp4_capture(&estate, &content, NOW + raw);
        write_bitmap(storage.as_ref(), "drawers", &source.id, "adjectiveBitmap", raw);
        let fact = sp4_add_fact(&estate, storage.as_ref(), &source.id, &content, &format!("v6-{raw}"), 0);
        let content_kind = store
            .get_drawer(&source.id)
            .expect("get source")
            .expect("source present")
            .content_kind()
            .raw_value();
        let work_key = format!("sp4-work-{raw}");
        let result_id = format!("sp4-result-{raw}");
        let revision = format!("sp4-revision-{raw}");
        let context = FactDerivationPublicationContext::new(result_id.clone(), work_key.clone(), revision.clone(), content_kind);
        let guard = FactDerivationSourceGuard {
            source_id: source.id.clone(),
            content: content.clone(),
            content_kind,
            adjective_bitmap: raw,
            provenance: 0,
        };
        FactDerivationBindingStore::publish(&context, std::slice::from_ref(&fact), &guard, storage.row_store().as_ref())
            .expect("publish derivation");
        storage
            .row_store()
            .upsert(
                "derivation_acceptance",
                BTreeMap::from([
                    ("work_key_digest".to_string(), TypedValue::Text(work_key)),
                    ("result_id".to_string(), TypedValue::Text(result_id)),
                    ("source_revision_digest".to_string(), TypedValue::Text(revision)),
                ]),
                &["work_key_digest".to_string()],
            )
            .expect("acceptance pointer");
        seeded.insert(fact.id.clone(), raw);
        facts.push(fact);
    }
    let visible = FactDerivationBindingStore::filter_accepted_fact_derivations(storage.as_ref(), &*store, facts)
        .expect("filter accepted derivations");
    let ids: Vec<String> = visible.into_iter().map(|f| f.id).collect();
    if let Some(mismatch) =
        admitted_mismatch("derivation filter, source raw", &sp4_raws(&seeded, &ids), &sp4_source_raws())
    {
        panic!("{mismatch}");
    }
}
