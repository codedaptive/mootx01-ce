use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

pub(super) use super::bound_fact_support::{
    acceptance_schema, add_fact, bound_estate, bound_fact, capture, write_pointer_row, Binding, ACCEPTANCE_TABLE, NOW,
};

pub(super) const GLK_FORMAT_KIT: &str = "GLKEstateFormat";
pub(super) const GLK_FORMAT_TABLE: &str = "glk_estate_format";

pub(super) struct PointerSource {
    pub(super) pointers: BTreeMap<String, FactDerivationAcceptancePointer>,
}

impl FactDerivationAcceptanceSource for PointerSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        Ok(true)
    }

    fn acceptance_pointer(&self, work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        Ok(self.pointers.get(work_key_digest).cloned())
    }
}

pub(super) fn bare_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)))
}

impl Binding {
    pub(super) fn accepting_pointer(&self) -> FactDerivationAcceptancePointer {
        FactDerivationAcceptancePointer::new(self.result_id.clone(), self.revision.clone())
    }
}

pub(super) fn ids(facts: &[KGFact]) -> BTreeSet<String> {
    facts.iter().map(|f| f.id.clone()).collect()
}

pub(super) fn install(estate: &Estate, source: Arc<dyn FactDerivationAcceptanceSource>) {
    assert!(estate.install_fact_derivation_acceptance_source(Some(source)), "install reports a source installed");
}
