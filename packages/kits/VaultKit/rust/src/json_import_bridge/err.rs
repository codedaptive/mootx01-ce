use crate::error::VaultKitError;

/// Every decode and validation rule in `JsonSeedFile::parse` answers with the
/// seed-file class, which the ARIA surface reports as the caller's argument
/// problem. Path, byte-ceiling, read and lineage-collision failures in
/// `import_seed_windowed` and `present_records` build
/// `VaultKitError::AdapterError` directly and stay availability refusals.
pub(super) fn err(message: String) -> VaultKitError {
    VaultKitError::SeedFileInvalid(message)
}
