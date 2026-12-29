use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, atomic::AtomicUsize};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::fact_derivation_binding::{FactDerivationBindingStore, FactDerivationPublicationContext, FactDerivationSourceGuard};
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::bound_fact_support as support;
use super::filter_accepted_fact_derivations_fakes::{CountingStorage, Source};

pub struct Fixture { pub store: Arc<InMemoryDrawerStore>, pub estate: Estate, pub storage: Arc<dyn Storage>, pub counter: CountingStorage, pub source_id: String }
impl Fixture {
    pub fn new() -> Self {
        let (store, estate, storage) = support::bound_estate("batch");
        storage.open(&support::acceptance_schema()).unwrap();
        let source_id = support::capture(&estate, "batch source", support::NOW);
        let counter = CountingStorage { base: storage.clone(), calls: Arc::new(AtomicUsize::new(0)) };
        Self { store, estate, storage, counter, source_id }
    }
    pub fn fact(&self, label: &str) -> KGFact {
        support::add_fact(&self.estate, &self.source_id, "batch source", label, support::NOW + 1)
    }
    pub fn gone_fact(&self) -> KGFact {
        let fact = support::bound_fact(&*self.store, &self.estate, self.storage.as_ref(), "missing-drawer", support::NOW + 2);
        self.delete("drawers", &fact.source_drawer_id);
        fact
    }
    pub fn bind(&self, fact: &KGFact, work: &str) {
        let kind = self.store.get_drawer(&self.source_id).unwrap().unwrap().content_kind().raw_value();
        let context = FactDerivationPublicationContext::new("result", work, "revision", kind);
        let guard = FactDerivationSourceGuard { source_id: self.source_id.clone(), content: "batch source".into(), content_kind: kind, adjective_bitmap: 0, provenance: 0 };
        FactDerivationBindingStore::publish(&context, std::slice::from_ref(fact), &guard, self.storage.row_store().as_ref()).unwrap();
    }
    pub fn accept(&self, work: &str) {
        support::write_pointer_row(self.storage.as_ref(), work, &FactDerivationAcceptancePointer::new("result", "revision"));
    }
    pub fn source(&self, works: &[&str]) -> Arc<Source> {
        Arc::new(Source { calls: AtomicUsize::new(0), asked: Mutex::new(Vec::new()), pointers: works.iter().map(|w| ((*w).into(), FactDerivationAcceptancePointer::new("result", "revision"))).collect() })
    }
    pub fn set(&self, table: &str, id: &str, column: &str, value: TypedValue) {
        self.storage.row_store().update(table, BTreeMap::from([(column.into(), value)]), &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))).unwrap();
    }
    pub fn delete(&self, table: &str, id: &str) {
        self.storage.row_store().delete(table, &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))).unwrap();
    }
}

pub fn oracle(storage: &dyn Storage, store: &dyn DrawerStore, source: Option<&dyn FactDerivationAcceptanceSource>, facts: Vec<KGFact>) -> Result<Vec<KGFact>, LocusKitError> {
    if facts.is_empty() || !FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(storage, source)? { return Ok(facts); }
    let rows = storage.row_store();
    let mut visible = Vec::new();
    for fact in facts {
        let query = |table: &str, column: &str, id: &str| rows.query(table, Some(&StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(id.into()))), &[], Some(1), None).map_err(LocusKitError::Storage);
        let persisted = query("kg_facts", "id", &fact.id)?;
        let Some(persisted) = persisted.first() else { continue; };
        let marker = persisted.get("derivation_result_id");
        let binding = query("fact_derivation_bindings", "id", &fact.id)?;
        let Some(binding) = binding.first() else { if matches!(marker, None | Some(TypedValue::Null)) { visible.push(fact); } continue; };
        let (Some(TypedValue::Text(result)), Some(TypedValue::Text(work)), Some(TypedValue::Text(revision)), Some(TypedValue::Int(kind))) = (binding.get("result_id"), binding.get("work_key_digest"), binding.get("source_revision_digest"), binding.get("content_kind")) else { continue; };
        if !matches!(marker, None | Some(TypedValue::Null)) && marker != Some(&TypedValue::Text(result.clone())) { continue; }
        let Some(drawer) = store.get_drawer(&fact.source_drawer_id)? else { continue; };
        let digest: String = substrate_kernel::sha256::hash(drawer.content.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        if !drawer.is_fact_extraction_source() || drawer.content_kind().raw_value() != *kind || fact.source_digest != digest { continue; }
        if let Some(source) = source {
            if source.acceptance_pointer(work)?.is_some_and(|p| p.result_id == *result && p.source_revision_digest == *revision) { visible.push(fact); }
        } else {
            let pointer = query("derivation_acceptance", "work_key_digest", work)?;
            if pointer.first().is_some_and(|p| p.get("result_id") == Some(&TypedValue::Text(result.clone())) && p.get("source_revision_digest") == Some(&TypedValue::Text(revision.clone()))) { visible.push(fact); }
        }
    }
    Ok(visible)
}
