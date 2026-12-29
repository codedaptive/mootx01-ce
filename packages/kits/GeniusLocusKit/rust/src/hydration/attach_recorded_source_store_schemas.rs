// hydration/attach_recorded_source_store_schemas.rs — declares on a storage the source-store tables
// an existing estate already holds.

use persistence_kit::storage::Storage;
use super::source_store_schemas;
/// Register on `storage`, with `open_existing` (no DDL, no write), every
/// source-store declaration whose ledger records exactly its version, so the
/// tables an existing estate already holds are declared on this storage
/// instance before any GLK read or write there (S-205 item 5, S-225). A
/// declaration whose ledger reads 0 is skipped: the estate does not have it
/// yet, and `provision` or `mootx01 upgrade` creates it. One whose ledger
/// records another version is skipped too: the format gate refuses that
/// estate, or its migration capsule or the frozen composite registers the
/// layout it holds. Errs when a recorded table fails validation.
///
/// The format table's declaration is attached first by the same rule:
/// GLK's acceptance source reads `glk_estate_format` and
/// `derivation_acceptance` for LocusKit's fact readers
/// (`FactDerivationBindingStore`), on the storage GLK hands them, and
/// cannot declare either, so both are declared once open returns.
/// Swift twin: `GeniusLocusKitSchema.attachRecordedSourceStoreDeclarations(on:)`.
pub fn attach_recorded_source_store_schemas(storage: &dyn Storage) -> persistence_kit::StorageResult<()> {
    let format = std::iter::once(crate::estate_format::EstateFormatStore::schema_declaration());
    for schema in format.chain(source_store_schemas()) {
        if storage.current_schema_version_for(&schema.kit_id)? != schema.version { continue; }
        storage.open_existing(&schema)?;
    }
    Ok(())
}
