use queuekit::{PersistenceKitBackend, QueueKit};

use super::make_backend;

pub fn make_kit() -> QueueKit<PersistenceKitBackend> {
    QueueKit::new(make_backend())
}
