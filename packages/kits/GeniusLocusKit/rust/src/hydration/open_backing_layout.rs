use super::{component_schemas, composite_schema};
use crate::derivations::DerivationStore;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::{Storage, StorageResult};

pub(crate) fn open_backing_layout(storage: &dyn Storage) -> StorageResult<()> {
    let composite = composite_schema();
    let source_bound = [
        DerivationStore::schema_declaration().kit_id,
        FactDerivationBindingStore::schema_declaration().kit_id,
    ];
    let mut components = component_schemas();
    components.retain(|component| !source_bound.contains(&component.kit_id));
    if storage.current_schema_version_for(&composite.kit_id)? != 0 {
        storage.open_existing(&composite)?;
        return components.iter().try_for_each(|component| storage.open_existing(component));
    }
    for component in &components {
        storage.open(component)?;
    }
    storage.open(&composite)
}
