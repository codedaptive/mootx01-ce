use super::composite_schema;
use persistence_kit::{SchemaDeclaration, Storage, StorageResult};

/// Open one component on first use. An estate that records the current composite already holds every
/// component, so a missing one is refused there and never created.
pub(crate) fn open_component(storage: &dyn Storage, component: &SchemaDeclaration) -> StorageResult<()> {
    let composite = composite_schema();
    if storage.current_schema_version_for(&composite.kit_id)? == composite.version {
        storage.open_existing(component)
    } else {
        storage.open(component)
    }
}
