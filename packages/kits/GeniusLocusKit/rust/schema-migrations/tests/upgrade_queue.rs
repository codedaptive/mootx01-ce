use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};

pub(crate) fn upgrade_queue() -> QueueKit<Box<dyn QueueBackend>> {
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
    QueueKit::new(Box::new(PersistenceKitBackend::new(storage)))
}
