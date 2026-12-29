use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration};
use queuekit::PersistenceKitBackend;

pub fn make_backend() -> PersistenceKitBackend {
    let cfg = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage = Arc::new(InMemoryStorage::new(cfg));
    PersistenceKitBackend::open_schema(storage.as_ref()).expect("open_schema");
    PersistenceKitBackend::new(storage)
}
