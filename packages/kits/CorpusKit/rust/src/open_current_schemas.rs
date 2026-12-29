use crate::below_current_schema::below_current_schema;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{SchemaDeclaration, Storage};

/// A former ledger ID and its current ID.
pub type FormerKitId = (&'static str, &'static str);

pub(crate) fn open_current_schemas(
    storage: &dyn Storage,
    declarations: &[SchemaDeclaration],
    former_kit_ids: &[FormerKitId],
) -> CorpusKitResult<()> {
    let mut versions = std::collections::HashMap::new();
    let mut version = |kit: &str| -> CorpusKitResult<i32> {
        use std::collections::hash_map::Entry;
        match versions.entry(kit.to_owned()) {
            Entry::Occupied(entry) => Ok(*entry.get()),
            Entry::Vacant(entry) => Ok(*entry.insert(ledger_version(storage, kit)?)),
        }
    };
    if let Some(below) = below_current_schema(declarations, former_kit_ids, &mut version)? {
        return Err(CorpusKitError::MigrationRequired { stored: below.stored, required: below.required });
    }
    for declaration in declarations {
        match versions[declaration.kit_id.as_str()] {
            0 => storage.migrate(declaration),
            _ => storage.open_existing(declaration),
        }.map_err(|e| {
            CorpusKitError::StoreUnavailable(format!("corpus schema {} open: {e:?}", declaration.kit_id))
        })?;
    }
    Ok(())
}

/// Read the recorded schema version for one kit.
pub fn ledger_version(storage: &dyn Storage, kit_id: &str) -> CorpusKitResult<i32> {
    storage.current_schema_version_for(kit_id).map_err(|e| {
        CorpusKitError::StoreUnavailable(format!("corpus schema {kit_id} version read: {e:?}"))
    })
}

/// Pair each former ledger ID with the current ID.
pub fn former_ids(former: &'static [&'static str], current: &'static str) -> Vec<FormerKitId> {
    former.iter().map(|id| (*id, current)).collect()
}
