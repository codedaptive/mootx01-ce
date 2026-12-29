use super::StepCause;
use locus_kit::error::LocusKitError;

/// Opens the LocusKit schema on `storage` through LocusKit's `open_current` (`frozen` registers an existing
/// store without DDL). A storage failure is kept as the bare `StorageError`, the way Swift's `openCurrent`
/// rethrows it, so the step prints the same cause text in both ports; every other refusal (for example
/// `MigrationRequired` below the current schema) is kept as the `LocusKitError`.
pub(super) fn open_locus_kit_current(storage: &dyn persistence_kit::Storage, frozen: bool) -> Result<(), StepCause> {
    match locus_kit::schema::open_current(storage, frozen) {
        Ok(_) => Ok(()),
        Err(LocusKitError::Storage(error)) => Err(StepCause::owner_display(error)),
        Err(error) => Err(StepCause::owner_display(error)),
    }
}
