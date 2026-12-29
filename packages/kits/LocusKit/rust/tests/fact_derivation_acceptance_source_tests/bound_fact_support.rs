use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_derivation_acceptance_source::FactDerivationAcceptancePointer;
use locus_kit::fact_derivation_binding::{FactDerivationBindingStore, FactDerivationPublicationContext, FactDerivationSourceGuard};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

pub(super) const NOW: i64 = 1_790_000_000_000;
pub(super) const ACCEPTANCE_TABLE: &str = "derivation_acceptance";

pub(super) fn acceptance_schema() -> SchemaDeclaration {
    SchemaDeclaration::new("R305DerivationAcceptanceFixture", 1, vec![TableDeclaration::new(
        ACCEPTANCE_TABLE,
        vec![
            ColumnDeclaration::text("work_key_digest"),
            ColumnDeclaration::text("result_id"),
            ColumnDeclaration::text("source_revision_digest"),
        ],
        vec!["work_key_digest".into()],
    )])
}

pub(super) fn bound_estate(owner: &str) -> (Arc<InMemoryDrawerStore>, Estate, Arc<dyn Storage>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("drawer store"));
    let storage = store.storage().expect("storage");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("binding schema");
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new(owner), None)
        .expect("estate");
    (store, estate, storage)
}

pub(super) fn digest(text: &str) -> String {
    substrate_kernel::sha256::hash(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn capture(estate: &Estate, content: &str, at: i64) -> String {
    estate
        .capture(CaptureFrame::new(content, CaptureChannel::Typed, "r305", LatticeAnchor::udc("004"), "r305-fixture", "r305-test"), at)
        .expect("capture source")
        .id
}

pub(super) fn add_fact(estate: &Estate, source_id: &str, content: &str, label: &str, at: i64) -> KGFact {
    let mut fact = KGFact::new(format!("r305-{label}"), format!("subject {label}"), "r305_predicate".into(),
        format!("object {label}"), source_id.to_string(), at);
    fact.added_by = "r305-fixture".into();
    fact.evidence_quote = content.to_string();
    fact.evidence_start = 0;
    fact.evidence_end = content.chars().count() as i64;
    fact.evidence_start_utf8_byte = 0;
    fact.evidence_end_utf8_byte = content.len() as i64;
    fact.source_digest = digest(content);
    fact.extractor_provider_id = "fixture".into();
    fact.extractor_model_id = "fixture".into();
    fact.extractor_model_version = "1".into();
    fact.extraction_schema_version = "r305-v1".into();
    estate.add_kg_fact(&fact).expect("insert KGFact");
    fact
}

pub(super) struct Binding {
    pub(super) work_key: String,
    pub(super) result_id: String,
    pub(super) revision: String,
}

impl Binding {
    pub(super) fn of(label: &str) -> Self {
        Binding { work_key: format!("work-{label}"), result_id: format!("result-{label}"), revision: format!("revision-{label}") }
    }
}

pub(super) fn bound_fact(store: &dyn DrawerStore, estate: &Estate, storage: &dyn Storage, label: &str, at: i64) -> KGFact {
    let content = format!("r305 source {label}");
    let source_id = capture(estate, &content, at);
    let fact = add_fact(estate, &source_id, &content, label, at);
    let content_kind = store.get_drawer(&source_id).expect("get source").expect("source present").content_kind().raw_value();
    let binding = Binding::of(label);
    let context = FactDerivationPublicationContext::new(binding.result_id, binding.work_key, binding.revision, content_kind);
    let guard = FactDerivationSourceGuard { source_id, content, content_kind, adjective_bitmap: 0, provenance: 0 };
    FactDerivationBindingStore::publish(&context, std::slice::from_ref(&fact), &guard, storage.row_store().as_ref())
        .expect("publish derivation");
    fact
}

pub(super) fn write_pointer_row(storage: &dyn Storage, work_key: &str, pointer: &FactDerivationAcceptancePointer) {
    storage.row_store().upsert(ACCEPTANCE_TABLE, BTreeMap::from([
        ("work_key_digest".to_string(), TypedValue::Text(work_key.to_string())),
        ("result_id".to_string(), TypedValue::Text(pointer.result_id.clone())),
        ("source_revision_digest".to_string(), TypedValue::Text(pointer.source_revision_digest.clone())),
    ]), &["work_key_digest".to_string()]).expect("acceptance pointer row");
}
