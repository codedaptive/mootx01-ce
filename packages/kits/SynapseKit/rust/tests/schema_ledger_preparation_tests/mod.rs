mod ledger_rename;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaDeclaration, Storage};
use std::sync::Arc;
use synapsekit::{VectorRepresentationClaims, VectorStore};
use uuid::Uuid;

fn seed_ledger(storage: &dyn Storage, kit_id: &str, version: i32) {
    storage
        .migrate(&SchemaDeclaration::new(kit_id, version, vec![]))
        .expect("seed ledger row");
}

fn version(storage: &dyn Storage, kit_id: &str) -> i32 {
    storage
        .current_schema_version_for(kit_id)
        .expect("ledger version")
}

fn in_memory() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )))
}
