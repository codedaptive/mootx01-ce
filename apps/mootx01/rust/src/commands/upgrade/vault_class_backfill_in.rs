/// The vault-class backfill over `storage`, with the step's transcript lines.
/// Separated from the quiesce for the tests, which run it on fixture estates
/// only.
pub(super) fn vault_class_backfill_in(storage: &dyn persistence_kit::Storage) -> persistence_kit::StorageResult<()> {
    let result = vault_kit::vault_class_marker::backfill(storage);
    let closed = storage.close();
    let result = result.and_then(|report| closed.map(|()| report));
    match result {
        Ok(0) => println!("  ✓ vault-class marks: nothing to backfill"),
        Ok(marked) => println!("  ✓ vault-class backfill: {marked} vault-imported drawer(s) marked"),
        Err(error) => return Err(error),
    }
    Ok(())
}
